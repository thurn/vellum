//! Opening positions for mana abilities, mana production replacements and mana-spent
//! conditions.

use vellum_card::{
    AbilityKind, CardDef, Condition, Cost, Filter, Kinds, ManaColor, ManaCost, ManaSet, Term, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use super::{Opening, matches};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::{CARDS, names};

/// For each kind of mana a free mana ability of the card makes, a card whose mana cost is one
/// symbol of that kind, cast with the card as player 0's only mana source and left on the
/// stack. The ability pays for it only if it makes that kind, so a product with that kind
/// swapped for another leaves the spell uncast: the scenario fails. Spending is how the
/// oracles see a choice of kinds ("Add {R} or {G}", "one mana of any color"), since a scenario
/// action names an ability, not the kind its controller chooses.
pub(in crate::derive) fn spent_kind_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        let mut kinds = 0u8;
        for ability in def.face(face).abilities {
            if ability.kind() == AbilityKind::Mana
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
            let Some(spell) = one_symbol_card(def, color) else {
                continue;
            };
            let mut opening = Opening::new(def, place, format!("spend {color:?} mana on {spell}"));
            let mine = &mut opening.start.setup.players[P0.index()];
            mine.permanents = Vec::leak(
                mine.permanents
                    .iter()
                    .copied()
                    .filter(|p| p.card == def.name)
                    .collect(),
            );
            opening.cast(def, P0, spell);
            // Whether it could be cast is the question; what it does would only add questions.
            opening.stimuli.push(Stimulus::Hold);
            openings.push(opening);
        }
    }
    openings
}

/// A card in the card table, other than `def`, whose mana cost is one symbol of `color`: a
/// creature with the fewest abilities, else any card with the fewest, the first in the table
/// among equals.
fn one_symbol_card(def: &CardDef, color: ManaColor) -> Option<&'static str> {
    let mut symbols = [0; 6];
    symbols[color.index()] = 1;
    let cost = ManaCost::new(0, symbols);
    (CARDS.cards().iter())
        .filter(|card| card.name != def.name && card.faces.len() == 1 && card.front().cost == cost)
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
            if ability.kind() != AbilityKind::Mana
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
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, def.name, index)));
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
    let (land, ability) = CARDS.cards().iter().copied().find_map(|land| {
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
                ability.kind() == AbilityKind::Mana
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

pub(super) fn lands_for_mana_spent(price: ManaCost, required: ManaCost) -> Option<Vec<Permanent>> {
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
