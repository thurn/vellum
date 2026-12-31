//! Library match and near-miss selection for `Effect::Search` and `Effect::Dig` witnesses, and
//! the choice of a graveyard card to target.

use vellum_card::words::{SubtypeWord, Words};
use vellum_card::{CardDef, Comparison, Filter, Seat, StatValue, Subtype, Supertypes, Zone};
use vellum_scenario::{P0, P1};

use super::{ask, narrowed, rebuilt, type_other, type_swapped};
use crate::derive::candidates::{Candidates, Question};
use crate::{CARDS, names, props};

static SINGLE_FACE_LIBRARY: std::sync::OnceLock<Candidates> = std::sync::OnceLock::new();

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
    let exclusive: Vec<Filter> = type_swapped(filter)
        .into_iter()
        .chain(narrowed(filter))
        .collect();
    let single_face = SINGLE_FACE_LIBRARY.get_or_init(|| {
        let mut list: Vec<&'static CardDef> = crate::derive::partner_cards()
            .iter()
            .chain(CARDS.from_store())
            .copied()
            .filter(|c| c.faces.len() == 1 && !crate::generate::never_dealt(c.front()))
            .collect();
        list.sort_by_key(|c| {
            let f = c.front();
            (f.abilities.len(), f.cost.mana_value(), c.name)
        });
        Candidates::new(list)
    });
    let ask = |filter| ask(single_face, filter, P0, Zone::Library, false);
    let mut out = Vec::new();
    for require_exclusive in [true, false] {
        if require_exclusive && exclusive.is_empty() {
            continue;
        }
        if out.len() >= count {
            break;
        }
        let mut parts = vec![ask(filter)];
        if require_exclusive {
            parts.extend((exclusive.iter()).map(|&other| Question::Not(Box::new(ask(other)))));
        }
        for card in single_face.accepted(Question::All(parts)) {
            if out.len() >= count {
                break;
            }
            if card.name != def.name && !out.contains(&card.name) {
                out.push(card.name);
            }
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
        Filter::Stat {
            stat,
            cmp,
            value: value @ (StatValue::Odd | StatValue::Even),
        } => {
            let value = if value == StatValue::Odd {
                StatValue::Even
            } else {
                StatValue::Odd
            };
            Some(Filter::Stat { stat, cmp, value })
        }
        Filter::Stat { stat, cmp, value } => {
            let flipped = match cmp {
                Comparison::AtMost | Comparison::Equal => Comparison::MoreThan,
                Comparison::MoreThan => Comparison::AtMost,
                Comparison::AtLeast => Comparison::LessThan,
                Comparison::LessThan | Comparison::Prime => Comparison::AtLeast,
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
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Multicolored
        | Filter::ColorCount(_) => Some(Filter::Any),
        _ => None,
    }
}

/// Distinct single-face cards (excluding `def`) that fail `filter` in `Zone::Library` while
/// matching each mutation neighbour of `filter`'s leaves, so a library holding only these cards
/// yields nothing under `filter` and finds a card under relaxed or swapped `SearchFilter`
/// mutants.
pub(in crate::derive) fn search_near_misses(def: &CardDef, filter: Filter) -> Vec<&'static str> {
    static SINGLE_FACE: std::sync::OnceLock<Candidates> = std::sync::OnceLock::new();
    if filter == Filter::Any {
        return Vec::new();
    }
    let single_face = SINGLE_FACE.get_or_init(|| {
        let cards = crate::derive::partner_cards().iter();
        Candidates::new(
            cards
                .chain(CARDS.from_store())
                .copied()
                .filter(|card| card.faces.len() == 1)
                .collect(),
        )
    });
    let ask = |filter| ask(single_face, filter, P0, Zone::Library, false);
    let find_card = |wanted: Filter, out: &[&'static str]| -> Option<&'static str> {
        let question = Question::All(vec![Question::Not(Box::new(ask(filter))), ask(wanted)]);
        single_face
            .accepted(question)
            .map(|card| card.name)
            .find(|name| *name != def.name && !out.contains(name))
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

/// Pick a graveyard card matching `filter`, preferring the opponent's graveyard and an
/// exclusive type match (such as a noncreature artifact over an artifact creature) so a
/// swapped `Types` leaf rejects it.
pub(in crate::derive) fn pick_graveyard_target(
    def: &CardDef,
    filter: Filter,
) -> Option<(Seat, &'static str)> {
    pick_unused_graveyard_target(def, filter, &|_| false)
}

/// [`pick_graveyard_target`] among the cards whose name `used` refuses, for a position that
/// needs several.
pub(in crate::derive) fn pick_unused_graveyard_target(
    def: &CardDef,
    filter: Filter,
    used: &impl Fn(&str) -> bool,
) -> Option<(Seat, &'static str)> {
    static CANDIDATES: std::sync::OnceLock<Candidates> = std::sync::OnceLock::new();
    let candidates = CANDIDATES.get_or_init(|| {
        Candidates::new(
            props::ALL
                .iter()
                .filter_map(|prop| CARDS.get(prop.card))
                .chain(crate::derive::partner_cards().iter().copied())
                .collect(),
        )
    });
    let swapped = type_swapped(filter);
    for player in [P1, P0] {
        let ask = |filter| ask(candidates, filter, player, Zone::Graveyard, false);
        let find = |question: Question| {
            candidates
                .accepted(question)
                .map(|card| card.name)
                .find(|&name| name != def.name && !used(name))
        };
        let others = (swapped.iter()).map(|&other| Question::NotKnown(Box::new(ask(other))));
        let exclusive = Question::All(std::iter::once(ask(filter)).chain(others).collect());
        if let Some(name) = find(exclusive).or_else(|| find(ask(filter))) {
            return Some((player, name));
        }
    }
    None
}
