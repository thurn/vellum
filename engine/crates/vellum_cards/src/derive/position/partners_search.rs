//! Library match and near-miss selection for `Effect::Search` and `Effect::Dig` witnesses.

use vellum_card::words::{SubtypeWord, Words};
use vellum_card::{CardDef, Comparison, Filter, Subtype, Supertypes, Zone};
use vellum_scenario::{P0, Permanent};

use super::{matches, narrowed, printed, rebuilt, type_other, type_swapped};
use crate::{CARDS, names, props};

/// Up to `count` distinct single-face cards (excluding `def`) matching `filter` in
/// `Zone::Library`, preferring cards that reject type-swapped, supertype-swapped, and narrowed
/// filter neighbours so both search-count and `SearchFilter` mutants differ.
pub(in crate::derive) fn library_matches(
    def: &CardDef,
    filter: Filter,
    count: usize,
) -> Vec<&'static str> {
    if count == 0 {
        return Vec::new();
    }
    if filter == Filter::Any {
        return [
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
            props::VANILLA.card,
            props::FLIER.card,
            props::ARTIFACT.card,
        ]
        .into_iter()
        .filter(|&c| c != def.name)
        .take(count)
        .collect();
    }
    let accepts = |card: &CardDef, f: Filter| {
        matches(f, P0, &|part| {
            printed(part, Permanent::new(card.name), card.front(), Zone::Library)
        })
    };
    let exclusive: Vec<Filter> = type_swapped(filter)
        .into_iter()
        .chain(narrowed(filter))
        .collect();
    let mut candidates: Vec<&'static CardDef> = CARDS
        .cards()
        .iter()
        .chain(CARDS.from_store())
        .copied()
        .filter(|c| c.name != def.name && c.faces.len() == 1 && accepts(c, filter) == Some(true))
        .collect();
    candidates.sort_by_key(|c| {
        let f = c.front();
        (f.abilities.len(), f.cost.mana_value(), c.name)
    });
    let mut out = Vec::new();
    for require_exclusive in [true, false] {
        if require_exclusive && exclusive.is_empty() {
            continue;
        }
        if out.len() >= count {
            break;
        }
        for card in &candidates {
            if out.len() >= count {
                break;
            }
            if out.contains(&card.name) {
                continue;
            }
            if require_exclusive && !exclusive.iter().all(|&ex| accepts(card, ex) == Some(false)) {
                continue;
            }
            out.push(card.name);
        }
    }
    out
}

fn mutated_search_leaf(filter: Filter) -> Option<Filter> {
    match filter {
        Filter::Types(types) => Some(Filter::Types(type_other(types))),
        Filter::Supertypes(supertypes) => {
            let other = if supertypes.contains(Supertypes::LEGENDARY) {
                Supertypes::SNOW
            } else {
                Supertypes::LEGENDARY
            };
            Some(Filter::Supertypes(other))
        }
        Filter::SubtypeWord(word) => {
            let other = if word.read(&Words::NONE) == Subtype::Aura {
                Subtype::Equipment
            } else {
                Subtype::Aura
            };
            Some(Filter::SubtypeWord(SubtypeWord::new(other)))
        }
        Filter::Stat { stat, cmp, value } => {
            let flipped = match cmp {
                Comparison::AtMost | Comparison::Equal => Comparison::MoreThan,
                Comparison::MoreThan => Comparison::AtMost,
                Comparison::AtLeast => Comparison::LessThan,
                Comparison::LessThan => Comparison::AtLeast,
            };
            Some(Filter::Stat {
                stat,
                cmp: flipped,
                value,
            })
        }
        Filter::Keywords(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::Multicolored => Some(Filter::Any),
        _ => None,
    }
}

/// Distinct single-face cards (excluding `def`) that fail `filter` in `Zone::Library` while
/// matching each mutation neighbour of `filter`'s leaves, so a library holding only these cards
/// yields nothing under `filter` and finds a card under relaxed or swapped `SearchFilter`
/// mutants.
pub(in crate::derive) fn search_near_misses(def: &CardDef, filter: Filter) -> Vec<&'static str> {
    if filter == Filter::Any {
        return Vec::new();
    }
    let accepts = |card: &CardDef, f: Filter| {
        matches(f, P0, &|part| {
            printed(part, Permanent::new(card.name), card.front(), Zone::Library)
        })
    };
    let find_card = |wanted: Filter, out: &[&'static str]| -> Option<&'static str> {
        CARDS
            .cards()
            .iter()
            .chain(CARDS.from_store())
            .copied()
            .find(|c| {
                c.name != def.name
                    && c.faces.len() == 1
                    && !out.contains(&c.name)
                    && accepts(c, filter) == Some(false)
                    && accepts(c, wanted) == Some(true)
            })
            .map(|c| c.name)
    };
    let mut out = Vec::new();
    match filter {
        Filter::All(parts) => {
            for (i, &part) in parts.iter().enumerate() {
                let mut found = None;
                if let Some(mutated) = mutated_search_leaf(part) {
                    let specific = rebuilt(parts, i, Some(mutated), false);
                    found = find_card(specific, &out);
                }
                if found.is_none() {
                    let negated = rebuilt(
                        parts,
                        i,
                        Some(Filter::Not(Box::leak(Box::new(part)))),
                        false,
                    );
                    found = find_card(negated, &out);
                }
                if let Some(card) = found {
                    out.push(card);
                }
            }
        }
        Filter::AnyOf(_) => {
            if let Some(card) = find_card(Filter::Not(Box::leak(Box::new(filter))), &out) {
                out.push(card);
            }
        }
        _ => {
            let mut found = None;
            if let Some(mutated) = mutated_search_leaf(filter) {
                found = find_card(mutated, &out);
            }
            if found.is_none() {
                found = find_card(Filter::Not(Box::leak(Box::new(filter))), &out);
            }
            if let Some(card) = found {
                out.push(card);
            }
        }
    }
    out
}
