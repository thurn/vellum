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
            openings.push(exact);

            // A copy on the battlefield can hide how many lands tapped. Float the payment
            // first so an overpayment stays in the pool. With one fewer land, the last land's
            // two mana cover the missing generic mana and the spell that follows.
            if price.generic > 0 && power.is_none() && def.name != names::LEONIN_SCIMITAR {
                let mut spare =
                    Opening::new(def, place, format!("spend one mana after ability {index}"));
                let short = ManaCost {
                    generic: price.generic - 1,
                    ..price
                };
                let Some(lands) = lands_for_mana_spent(short, ManaCost::NONE) else {
                    continue;
                };
                spare.fund(def, &lands);
                spare.permanent(P0, names::CITY_OF_TRAITORS);
                spare.admit(def, names::CITY_OF_TRAITORS);
                for land in &lands {
                    spare
                        .stimuli
                        .push(Stimulus::Try(Action::activate(P0, land.card, 0)));
                }
                spare.stimuli.extend([
                    Stimulus::Try(Action::activate(P0, names::CITY_OF_TRAITORS, 1)),
                    activate,
                ]);
                spare.cast(def, P0, names::LEONIN_SCIMITAR);
                spare.stimuli.push(Stimulus::Hold);
                openings.push(spare);
            }
        }
    }
    openings
}
