//! Openings that pay printed and reduced activation costs.

use vellum_card::{AbilityKind, CardDef, CounterKind, ManaCost, Measure, Zone};
use vellum_scenario::{Action, P0, Permanent};

use super::Opening;
use super::opening::{lands_for_mana_spent, source_name};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::{names, props};

/// Player 0 activates Jayemdae Tome's "{4}, {T}: Draw a card", whose generic mana the
/// reduction takes off. With `attach`, they first cast the card from hand on the Tome, as
/// an Aura that names "enchanted artifact". Four Islands pay for the reduced ability, and
/// for the Aura's {U}{U} before it.
pub(super) fn activate_reduced(def: &'static CardDef, place: Place, attach: bool) -> Opening {
    const TOME: &str = names::JAYEMDAE_TOME;
    let place = if attach { Place::Hand } else { place };
    let mut out = Opening::new(def, place, "activate an artifact's ability for less");
    out.permanent(P0, TOME);
    out.admit(def, TOME);
    for _ in 0..4 {
        out.permanent(P0, names::ISLAND);
    }
    if attach {
        out.cast(def, P0, def.name);
        out.aim(P0, TOME);
    }
    out.stimuli
        .push(Stimulus::Try(Action::activate(P0, TOME, 0)));
    out
}

/// Use the zone the ability works in, including the graveyard for embalm and eternalize.
/// The ordinary battlefield often has enough lands for both the printed and a higher cost.
pub(in crate::derive) fn activation_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let price = ability.cost().mana;
            let power = match ability.cost().measure() {
                Some(Measure::TotalPower(n)) if n > 0 => Some(n),
                _ => None,
            };
            if price.x != 0 || (price.is_zero() && power.is_none()) {
                continue;
            }
            let Some(mut resources) = lands_for_mana_spent(price, ManaCost::NONE) else {
                continue;
            };
            // One creature whose power exactly pays for crew or saddle
            // leaves no choice of which creature an oracle should tap.
            if let Some(power) = power {
                resources.push(
                    Permanent::new(props::COLORLESS_CREATURE.card)
                        .counters(CounterKind::PlusOne, power),
                );
            }
            let index = u8::try_from(index).expect("a face has fewer than 256 abilities");
            let activate = Stimulus::Try(Action::activate(P0, source_name(def, place), index));
            let mut exact = Opening::new(def, place, format!("pay exactly for ability {index}"));
            exact.fund(def, &resources);
            exact.stimuli.push(activate);
            // After embalm or eternalize resolves, the copy prevents the
            // snapshot from counting tapped lands. Observe payment first.
            if ability.graveyard_copy(face).is_some() {
                exact.stimuli.push(Stimulus::Hold);
            }
            openings.push(exact);

            // A copy can hide the number of lands tapped. Leave a single
            // mana in the pool instead. All the colored sources are needed,
            // and omitting even the smallest colorless source leaves the
            // player at least one short. Neither oracle has to choose a plan.
            if price.generic > 0 && power.is_none() && def.name != names::LEONIN_SCIMITAR {
                let mut spare =
                    Opening::new(def, place, format!("spend one mana after ability {index}"));
                let colored = ManaCost {
                    generic: 0,
                    ..price
                };
                let Some(mut sources) = lands_for_mana_spent(colored, ManaCost::NONE) else {
                    continue;
                };
                let mut needed = u16::from(price.generic) + 1;
                if needed % 2 == 1 {
                    sources.push(Permanent::new(names::GRIM_MONOLITH));
                    needed -= 3;
                }
                sources.extend(std::iter::repeat_n(
                    Permanent::new(names::CITY_OF_TRAITORS),
                    usize::from(needed / 2),
                ));
                spare.fund(def, &sources);
                for card in [names::GRIM_MONOLITH, names::CITY_OF_TRAITORS] {
                    if sources.iter().any(|p| p.card == card) {
                        spare.admit(def, card);
                    }
                }
                spare.stimuli.push(activate);
                spare.cast(def, P0, names::LEONIN_SCIMITAR);
                spare.stimuli.push(Stimulus::Quiet);
                openings.push(spare);
            }
        }
    }
    openings
}
