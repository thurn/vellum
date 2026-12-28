//! Opening positions for mana abilities, mana production replacements and mana-spent
//! conditions.

use vellum_card::{
    Ability, AbilityKind, CardDef, Condition, Cost, CostAction, Filter, Kinds, ManaColor, ManaCost,
    ManaRestriction, ManaSet, Rewrite, Term, Types,
};
use vellum_engine::{CardTable, TurnStep, Zone};
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use super::{Opening, matches};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{CARDS, names, props};

mod last;
mod late;
mod tokens;

pub(in crate::derive) use last::{commander_mana, last_mana_openings};
pub(in crate::derive) use late::{late_mana_openings, tapped_sacrifice_openings};

use tokens::{append_extra_token_product_openings, token_opening};
pub(in crate::derive) use tokens::{
    colorless_ability_spender, make_token_beside, token_activation_openings,
};

/// Only abilities available from this permanent can fund a battlefield opening.
fn battlefield_mana(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Mana && ability.zones().contains(Zone::Battlefield)
}

/// For each kind of mana a free mana ability of the card makes, a card whose mana cost is one
/// symbol of that kind, cast with the card as player 0's only mana source and left on the
/// stack. The ability pays for it only if it makes that kind, so a product with that kind
/// swapped for another leaves the spell uncast: the scenario fails. Spending is how the
/// oracles see a choice of kinds ("Add {R} or {G}", "one mana of any color"), since a scenario
/// action names an ability, not the kind its controller chooses. The label names the mana
/// color rather than the chosen witness spell so adding another eligible card to the pool does
/// not rename the generated scenario or its recording.
pub(in crate::derive) fn spent_kind_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    spent_kinds_at(cards, def, Place::of(def))
}

fn spent_kinds_at(
    cards: &CardTable,
    def: &'static CardDef,
    places: impl IntoIterator<Item = Place>,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in places {
        let Place::Battlefield(face) = place else {
            continue;
        };
        let mut kinds = 0u8;
        for ability in def.face(face).abilities {
            if battlefield_mana(ability)
                && ability.cost().mana.is_zero()
                && let [
                    Term {
                        kinds: Kinds::Fixed(colors),
                        ..
                    },
                ] = ability.product()
            {
                kinds |= colors;
            }
        }
        for color in ManaColor::ALL {
            if kinds & ManaSet::one(color).colors == 0 {
                continue;
            }
            let Some(spell) = spell_for(cards, def, color, 0) else {
                continue;
            };
            let mut opening = Opening::new(def, place, format!("spend {color:?} mana"));
            opening.fund(def, &[]);
            opening.cast(def, P0, spell);
            // Whether it could be cast is the question; what it does would only add questions.
            opening.stimuli.push(Stimulus::Announce);
            openings.push(opening);
        }
        // Append openings for multi-term and spend-restricted free mana abilities so
        // existing scenario numbers stay stable.
        let mut multi_kinds = 0u8;
        for ability in def.face(face).abilities {
            if !battlefield_mana(ability) || !ability.cost().mana.is_zero() {
                continue;
            }
            let terms = ability.product();
            if terms.len() > 1 {
                for term in terms {
                    if let Kinds::Fixed(colors) = term.kinds {
                        multi_kinds |= colors;
                    }
                }
            }
            if let Some(restriction) = ability.spend() {
                append_restricted_openings(cards, def, place, restriction, terms, &mut openings);
                openings.extend(super::foretell::with_mana(def, place, restriction));
                openings.extend(late::turn_creature_face_up_with_mana(
                    def,
                    place,
                    restriction,
                    terms,
                ));
            }
        }
        for color in ManaColor::ALL {
            let bit = ManaSet::one(color).colors;
            if multi_kinds & bit == 0 || kinds & bit != 0 {
                continue;
            }
            let Some(spell) = spell_for(cards, def, color, 0) else {
                continue;
            };
            let mut opening = Opening::new(def, place, format!("spend {color:?} mana"));
            opening.fund(def, &[]);
            opening.cast(def, P0, spell);
            opening.stimuli.push(Stimulus::Announce);
            openings.push(opening);
        }
    }
    openings
}

fn append_restricted_openings(
    cards: &CardTable,
    def: &'static CardDef,
    place: Place,
    restriction: &ManaRestriction,
    terms: &[Term],
    openings: &mut Vec<Opening>,
) {
    let mut restricted_kinds = 0u8;
    for term in terms {
        if let Kinds::Fixed(colors) = term.kinds {
            restricted_kinds |= colors;
        }
    }
    let mut covered = Vec::new();
    for color in ManaColor::ALL {
        if restricted_kinds & ManaSet::one(color).colors == 0 {
            continue;
        }
        let Some(spell) = spell_for_restriction(cards, def, color, 0, Some(restriction)) else {
            continue;
        };
        if spell_for(cards, def, color, 0) == Some(spell) {
            continue;
        }
        covered.push(spell);
        let mut opening = Opening::new(def, place, format!("spend restricted {color:?} mana"));
        opening.fund(def, &[]);
        opening.cast(def, P0, spell);
        opening.stimuli.push(Stimulus::Announce);
        openings.push(opening);
    }
    if let Filter::AnyOf(parts) = restriction.cast {
        append_any_of_parts(
            cards,
            def,
            place,
            restriction,
            restricted_kinds,
            parts,
            &covered,
            openings,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn append_any_of_parts(
    cards: &CardTable,
    def: &'static CardDef,
    place: Place,
    restriction: &ManaRestriction,
    restricted_kinds: u8,
    parts: &[Filter],
    covered: &[&'static str],
    openings: &mut Vec<Opening>,
) {
    for (part_ix, &part) in parts.iter().enumerate() {
        if covered.iter().any(|&name| {
            CARDS
                .get(name)
                .is_some_and(|card| matches(part, card, P0, Zone::Hand))
        }) {
            continue;
        }
        let part_restriction = ManaRestriction {
            cast: part,
            ..*restriction
        };
        let found = (0..=1u8).find_map(|generic| {
            ManaColor::ALL.into_iter().find_map(|color| {
                if restricted_kinds & ManaSet::one(color).colors == 0 {
                    return None;
                }
                let spell =
                    spell_for_restriction(cards, def, color, generic, Some(&part_restriction))?;
                (spell_for(cards, def, color, generic) != Some(spell))
                    .then_some((color, generic, spell))
            })
        });
        if let Some((color, generic, spell)) = found {
            let mut opening = Opening::new(
                def,
                place,
                format!("spend restricted {color:?} mana (part {part_ix})"),
            );
            let resources: Vec<Permanent> =
                std::iter::repeat_n(Permanent::new(names::WASTES), usize::from(generic)).collect();
            opening.fund(def, &resources);
            opening.cast(def, P0, spell);
            opening.stimuli.push(Stimulus::Announce);
            openings.push(opening);
        }
    }
}

/// Append openings for modal double-faced cards whose back face is a land with free mana
/// abilities so existing scenario numbers stay stable.
fn append_modal_back_land_openings(
    cards: &CardTable,
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    if def.shape != vellum_card::definition::Shape::Modal {
        return;
    }
    let Some(back) = def.faces.get(1) else {
        return;
    };
    if !back.types.contains(Types::LAND) {
        return;
    }
    let mut back_kinds = 0u8;
    for ability in back.abilities {
        if !battlefield_mana(ability) || !ability.cost().mana.is_zero() {
            continue;
        }
        for term in ability.product() {
            if let Kinds::Fixed(colors) = term.kinds {
                back_kinds |= colors;
            }
        }
    }
    let enters_tapped = back.abilities.iter().any(|a| {
        a.replacement()
            .is_some_and(|r| matches!(r.rewrite, Rewrite::EntersTapped))
    });
    // A land play names the card, or the back face where the front is a land too.
    let card = if def.front().types.contains(Types::LAND) {
        back.name
    } else {
        def.name
    };
    for color in ManaColor::ALL {
        if back_kinds & ManaSet::one(color).colors == 0 {
            continue;
        }
        let Some(spell) = spell_for(cards, def, color, 0) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            Place::Hand,
            format!("play back face and spend {color:?} mana"),
        );
        opening.fund(def, &[]);
        opening
            .stimuli
            .push(Stimulus::Try(Action::PlayLand { player: P0, card }));
        if enters_tapped {
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
        }
        opening.cast(def, P0, spell);
        opening.stimuli.push(Stimulus::Announce);
        openings.push(opening);
    }
}

/// A card in `cards`, other than `def`, costing `generic` plus one symbol of `color`, with no
/// additional cost, which the opening might not be able to pay. A
/// creature with the fewest abilities, else any card with the fewest, the first in the table
/// among equals. When `cards` overrides [`CARDS`], the overriding cards are checked ahead of
/// [`CARDS`] so a test can supply an alternate witness without losing the rest of the pool.
fn spell_for(
    cards: &CardTable,
    def: &CardDef,
    color: ManaColor,
    generic: u8,
) -> Option<&'static str> {
    spell_for_restriction(cards, def, color, generic, None)
}

/// A card of the pool, other than `def`, whose mana cost is one symbol of `color`.
pub(in crate::derive) fn one_colored_spell(
    def: &CardDef,
    color: ManaColor,
) -> Option<&'static str> {
    spell_for(&CARDS, def, color, 0)
}

fn spell_for_restriction(
    cards: &CardTable,
    def: &CardDef,
    color: ManaColor,
    generic: u8,
    restriction: Option<&ManaRestriction>,
) -> Option<&'static str> {
    if restriction.is_some_and(|r| !r.from.contains(Zone::Hand)) {
        return None;
    }
    let mut symbols = [0; 6];
    symbols[color.index()] = 1;
    let cost = ManaCost::new(generic, symbols);
    let every_card: &CardTable = &CARDS;
    if std::ptr::eq(cards, every_card) {
        static SORTED: std::sync::OnceLock<Vec<&'static CardDef>> = std::sync::OnceLock::new();
        static SEARCHES: crate::derive::searches::Searches<
            (ManaCost, Option<Filter>),
            &'static str,
        > = crate::derive::searches::Searches::new();
        let sorted = SORTED.get_or_init(|| {
            let mut single: Vec<_> = crate::derive::partner_cards()
                .iter()
                .copied()
                .filter(|card| card.faces.len() == 1 && card.front().additional_cost.is_empty())
                .collect();
            single.sort_by_key(|card| {
                let front = card.front();
                (
                    !front.types.contains(Types::CREATURE),
                    front.abilities.len(),
                )
            });
            single
        });
        let cast_filter = restriction.map(|r| r.cast);
        return SEARCHES.first(
            (cost, cast_filter),
            sorted,
            |card| {
                (card.front().cost == cost
                    && cast_filter.is_none_or(|filter| matches(filter, card, P0, Zone::Hand)))
                .then_some(card.name)
            },
            |&name| name != def.name,
        );
    }
    cards
        .cards()
        .iter()
        .chain(crate::derive::partner_cards())
        .filter(|card| {
            card.name != def.name
                && card.faces.len() == 1
                && card.front().additional_cost.is_empty()
                && card.front().cost == cost
                && card.front().additional_cost.is_empty()
                && restriction.is_none_or(|r| matches(r.cast, card, P0, Zone::Hand))
        })
        .min_by_key(|card| {
            let front = card.front();
            (
                !front.types.contains(Types::CREATURE),
                front.abilities.len(),
            )
        })
        .map(|card| card.name)
}

/// Try a priced mana ability with several outputs directly. A spell's payment
/// may use a free ability of the same source and never reach the priced one.
pub(in crate::derive) fn priced_mana_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        for (index, ability) in def.face(face).abilities.iter().enumerate() {
            if !battlefield_mana(ability)
                || ability.cost().mana.is_zero()
                || !matches!(
                    ability.product(),
                    [Term { kinds: Kinds::Fixed(colors), .. }] if colors.count_ones() > 1
                )
            {
                continue;
            }
            let mut opening = Opening::new(def, place, format!("tap ability {index} for mana"));
            let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                def.face_name(face),
                index,
            )));
            openings.push(opening);
        }
    }
    openings
}

pub(super) fn threshold_replacement(
    def: &'static CardDef,
    place: Place,
    filter: Filter,
    minimum: u8,
) -> Option<Opening> {
    let (land, ability) = crate::derive::partner_cards()
        .iter()
        .copied()
        .find_map(|land| {
            if land.name == def.name
                || !land.front().types.contains(Types::LAND)
                || !matches(filter, land, P0, Zone::Battlefield)
            {
                return None;
            }
            land.front()
                .abilities
                .iter()
                .enumerate()
                .find(|(_, ability)| {
                    battlefield_mana(ability)
                        && ability.cost() == &Cost::TAP
                        && ability.produces().amount >= minimum
                        && ability.produces().colors.is_power_of_two()
                })
                .map(|(index, _)| (land.name, index))
        })?;
    let mut out = Opening::new(
        def,
        place,
        "tap a land that makes enough mana to be replaced",
    );
    out.permanent(P0, land);
    out.admit(def, land);
    out.stimuli.push(Stimulus::Try(Action::activate(
        P0,
        land,
        u8::try_from(ability).ok()?,
    )));
    Some(out)
}

/// Cast with only the lands needed for a mana-spent condition. Extra lands would let an oracle
/// choose a different payment, even when Vellum can replay its own choice.
pub(in crate::derive) fn spent_mana_openings(def: &'static CardDef) -> Vec<Opening> {
    let face = def.front();
    let mut costs = Vec::new();
    face.abilities
        .iter()
        .filter_map(|ability| match ability.condition() {
            Some(&Condition::SpentMana(cost)) if !costs.contains(&cost) => {
                costs.push(cost);
                Some(cost)
            }
            _ => None,
        })
        .filter_map(|cost| {
            let lands = lands_for_mana_spent(face.cost, cost)?;
            let mut opening = Opening::new(def, Place::Hand, format!("cast spending {cost:?}"));
            opening.start.setup.players[P0.index()].permanents = Vec::leak(lands);
            opening.stimuli.push(Stimulus::Try(ME.casts(def.name)));
            Some(opening)
        })
        .collect()
}

pub(in crate::derive) fn lands_for_mana_spent(
    price: ManaCost,
    required: ManaCost,
) -> Option<Vec<Permanent>> {
    if required.hybrid.has_pairs() || required.total(0) > price.total(0) {
        return None;
    }
    let mut paid = price.symbols.map(usize::from);
    let minimum = required.symbols.map(usize::from);
    for (colors, count) in price.hybrid.pairs() {
        for _ in 0..count {
            let color = (0..paid.len())
                .filter(|&color| colors & (1 << color) != 0)
                .max_by_key(|&color| minimum[color].saturating_sub(paid[color]))?;
            paid[color] += 1;
        }
    }
    for (color, paid) in paid.iter_mut().enumerate().take(5) {
        *paid += usize::from(price.hybrid.monocolored().count(color));
    }
    // Any remaining required color can pay part of the generic cost.
    let missing: usize = paid
        .iter()
        .zip(minimum)
        .map(|(&paid, minimum)| minimum.saturating_sub(paid))
        .sum();
    let spare = usize::from(price.generic).checked_sub(missing)?;
    for (paid, minimum) in paid.iter_mut().zip(minimum) {
        *paid = (*paid).max(minimum);
    }
    paid[ManaColor::White.index()] += spare;
    let names = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::STRIP_MINE,
    ];
    Some(
        names
            .into_iter()
            .zip(paid)
            .flat_map(|(land, count)| std::iter::repeat_n(Permanent::new(land), count))
            .collect(),
    )
}

/// A payment makes the chosen kind observable even when activation at priority
/// cannot name that kind. The basic lands that usually fund a scenario must not
/// be able to pay for the spell instead.
pub(in crate::derive) fn product_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (index, ability) in face.abilities.iter().enumerate() {
            if !battlefield_mana(ability) {
                continue;
            }
            let price = ability.cost().mana;
            let sacrificed = taps_and_sacrifices(ability);
            if price.is_zero() && !sacrificed {
                continue;
            }
            let others = if sacrificed { face.abilities } else { &[] };
            let Some((color, generic)) = payment(ability, others) else {
                continue;
            };
            let Some(lands) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            let mut out = Opening::new(def, place, format!("spend the mana from ability {index}"));
            out.fund(def, &lands);
            if sacrificed {
                reflect(&mut out, def);
            } else {
                // Select the priced ability before the payer can use a free one.
                let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
                out.stimuli
                    .push(Stimulus::Try(Action::activate(P0, def.face_name(f), index)));
            }
            spend(cards, def, out, color, generic, &mut openings);
        }
        for grant in face.grants {
            let Some((color, _)) = payment(grant, &[]) else {
                continue;
            };
            let mut out = Opening::new(def, place, format!("spend granted {color:?} mana"));
            // A grant to creatures, artifacts or lands needs a recipient. The
            // basic land can make the required color only through the grant.
            let land = if color == ManaColor::Blue {
                names::PLAINS
            } else {
                names::ISLAND
            };
            out.fund(
                def,
                &[
                    Permanent::new(props::VANILLA.card),
                    Permanent::new(props::ARTIFACT.card),
                    Permanent::new(land),
                ],
            );
            if face.abilities.iter().any(battlefield_mana) {
                // Keep the grantor from paying with its own mana ability.
                let mine = &mut out.start.setup.players[P0.index()];
                let mut board = mine.permanents.to_vec();
                for source in board.iter_mut().filter(|p| p.card == def.name) {
                    source.tapped = true;
                }
                mine.permanents = Vec::leak(board);
            }
            spend(cards, def, out, color, 0, &mut openings);
        }
    }
    for &token in def.tokens {
        for ability in token.front().abilities {
            if let Some((color, _)) = payment(ability, &[])
                && let Some(out) = token_opening(def, token, taps_and_sacrifices(ability), color)
            {
                spend(cards, def, out, color, 0, &mut openings);
            }
        }
    }
    // Append openings for multi-term and spend-restricted priced/sacrificed mana abilities
    // so existing scenario numbers stay stable.
    append_extra_product_openings(cards, def, &mut openings);
    super::mana_control::append_if_you_control_openings(cards, def, &mut openings);
    openings
}

fn append_extra_product_openings(
    cards: &CardTable,
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (index, ability) in face.abilities.iter().enumerate() {
            if !battlefield_mana(ability) {
                continue;
            }
            let price = ability.cost().mana;
            let sacrificed = taps_and_sacrifices(ability);
            if price.is_zero() && !sacrificed {
                continue;
            }
            let Some(lands) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            let (label, color, generic, restriction) = if ability.produces() == ManaSet::NONE {
                let mut fixed_colors = 0u8;
                for term in ability.product() {
                    if let Kinds::Fixed(colors) = term.kinds {
                        fixed_colors |= colors;
                    } else if term.kinds == Kinds::DifferentColors {
                        fixed_colors |= vellum_card::Colors::ALL.0;
                    }
                }
                let Some(color) = ManaColor::ALL
                    .into_iter()
                    .find(|&c| fixed_colors & ManaSet::one(c).colors != 0)
                else {
                    continue;
                };
                (
                    format!("spend the multi-term mana from ability {index}"),
                    color,
                    0,
                    ability.spend(),
                )
            } else if let Some(restriction) = ability.spend()
                && let others = if sacrificed { face.abilities } else { &[] }
                && let Some((color, generic)) = payment(ability, others)
                && spell_for_restriction(cards, def, color, generic, Some(restriction))
                    != spell_for(cards, def, color, generic)
            {
                (
                    format!("spend the restricted mana from ability {index}"),
                    color,
                    generic,
                    Some(restriction),
                )
            } else {
                continue;
            };
            let mut out = Opening::new(def, place, label);
            out.fund(def, &lands);
            if sacrificed {
                reflect(&mut out, def);
            } else {
                let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
                out.stimuli
                    .push(Stimulus::Try(Action::activate(P0, def.face_name(f), index)));
            }
            spend_with(cards, def, out, color, generic, restriction, openings);
        }
    }
    append_extra_token_product_openings(cards, def, openings);
    append_modal_back_land_openings(cards, def, openings);
}

/// The kind of mana whose spending shows what `ability` makes, if it is a mana ability of a
/// permanent.
pub(in crate::derive) fn mana_payment(ability: &Ability) -> Option<ManaColor> {
    payment(ability, &[]).map(|(color, _)| color)
}

/// A noncreature card that costs exactly `price` with no additional cost, which mana with
/// `restriction` can pay for. A
/// restriction changed to creature spells can't.
pub(in crate::derive) fn restricted_card(
    cards: &CardTable,
    def: &CardDef,
    price: ManaCost,
    restriction: &ManaRestriction,
) -> Option<&'static str> {
    (cards.cards().iter())
        .find(|card| {
            card.name != def.name
                && !card.is_only_for_ante()
                && card.faces.len() == 1
                && card.front().cost == price
                && card.front().additional_cost.is_empty()
                && !card.front().types.contains(Types::CREATURE)
                && matches(restriction.cast, card, P0, Zone::Hand)
        })
        .map(|card| card.name)
}

/// When doubling mana from a source that sacrifices itself, ask for a color
/// its other abilities cannot make. If the colors coincide, require one more
/// mana than those abilities make even after doubling.
fn payment(ability: &Ability, others: &[Ability]) -> Option<(ManaColor, u8)> {
    if !battlefield_mana(ability) {
        return None;
    }
    ManaColor::ALL
        .into_iter()
        .filter(|&color| ability.produces().includes(color))
        .map(|color| {
            let other = others
                .iter()
                .filter(|a| {
                    battlefield_mana(a)
                        && !a.cost().does(CostAction::Sacrifice)
                        && a.produces().includes(color)
                })
                .map(|a| 2 * a.produces().amount)
                .max()
                .unwrap_or(0);
            (color, other)
        })
        .min_by_key(|&(_, amount)| amount)
}

fn taps_and_sacrifices(ability: &Ability) -> bool {
    ability.cost().does(CostAction::Tap) && ability.cost().does(CostAction::Sacrifice)
}

/// A sacrificed source is gone in the snapshot. Doubling only mana made by
/// tapping makes the omitted tap visible as one less mana left after payment.
fn reflect(out: &mut Opening, def: &CardDef) {
    out.permanent(P0, names::MANA_REFLECTION);
    out.admit(def, names::MANA_REFLECTION);
}

pub(super) fn spend(
    cards: &CardTable,
    def: &CardDef,
    out: Opening,
    color: ManaColor,
    generic: u8,
    openings: &mut Vec<Opening>,
) {
    spend_with(cards, def, out, color, generic, None, openings);
}

fn spend_with(
    cards: &CardTable,
    def: &CardDef,
    mut out: Opening,
    color: ManaColor,
    generic: u8,
    restriction: Option<&ManaRestriction>,
    openings: &mut Vec<Opening>,
) {
    if let Some(spell) = spell_for_restriction(cards, def, color, generic, restriction) {
        out.cast(def, P0, spell);
        out.stimuli.push(Stimulus::Announce);
        openings.push(out);
    }
}

impl Opening {
    /// Replace the usual lands with just the resources for this payment.
    /// Keep the source's face, counters and tapped state, and any non-mana permanents.
    pub(in crate::derive) fn fund(&mut self, def: &CardDef, resources: &[Permanent]) {
        let mine = &mut self.start.setup.players[P0.index()];
        let keep = |p: &Permanent| {
            p.card == def.name
                || CARDS.get(p.card).is_some_and(|card| {
                    let face = card.face(p.face);
                    !face.types.contains(Types::LAND)
                        && !face.abilities.iter().any(battlefield_mana)
                })
        };
        mine.permanents = Vec::leak(
            mine.permanents
                .iter()
                .copied()
                .filter(keep)
                .chain(resources.iter().copied())
                .collect(),
        );
        // The original setup may have named a cost partner we just removed.
        if !self.start.interaction.is_empty() {
            self.start.interaction = Vec::leak(
                self.start
                    .interaction
                    .iter()
                    .copied()
                    .filter(|name| {
                        mine.exile.contains(name) || mine.permanents.iter().any(|p| p.card == *name)
                    })
                    .collect(),
            );
        }
    }
}
