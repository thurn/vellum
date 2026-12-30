//! Which costs ward can ask for.

use super::no_mana;
use crate::cost::{Chosen, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{CounterKind, Types};

/// Whether `ability` is ward with a cost its effect can ask for ([`Malformed::WardCost`]).
pub(in crate::check) const fn ward_cost_ok(ability: &crate::Ability) -> bool {
    let is_ward = matches!(
        ability.trigger(),
        Some(crate::Trigger {
            event: crate::TriggerEvent::BecomesTargetOfSpellOrAbility,
            ..
        })
    );
    let cost = ability.cost();
    let no_mana = no_mana(cost);
    is_ward
        && cost.mana.x == 0
        && match cost.parts() {
            [] => !no_mana,
            [CostPart::Life(n)] => *n > 0,
            // "Ward—Discard a card or pay {2}."
            [CostPart::OneOf(_)] => cost.discard_or_mana().is_some(),
            // "Ward—Pay life equal to Raubahn's power", "ward {X}, where X is the number of
            // experience counters you have", or a discard.
            [
                CostPart::LifeFor(_)
                | CostPart::GenericFor(_)
                | CostPart::DiscardAtRandom(1..)
                | CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        other: false,
                        measure: Measure::Count(1),
                        ..
                    },
                ),
            ] => no_mana,
            // A sacrifice, "Ward—Get five poison counters.", or "Ward—Blight 2."
            [
                CostPart::GetPoison(n)
                | CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        other: false,
                        measure: Measure::Count(n),
                        ..
                    },
                )
                | CostPart::Chosen(
                    CostAction::PutCounters(CounterKind::MinusOne, n),
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ] => no_mana && *n > 0,
            // "Ward—Collect evidence 4".
            [part] if matches!(part.evidence(), Some(1..)) => no_mana,
            // "Ward—Waterbend {4}".
            _ => cost.waterbends().is_some(),
        }
}
