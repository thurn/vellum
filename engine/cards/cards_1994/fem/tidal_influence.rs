// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Influence {2}{U}
//! Enchantment
//!
//! Cast this spell only if no permanents named Tidal Influence are on the battlefield.
//! This enchantment enters with a tide counter on it.
//! At the beginning of your upkeep, put a tide counter on this enchantment.
//! As long as there is exactly one tide counter on this enchantment, all blue creatures get -2/-0.
//! As long as there are exactly three tide counters on this enchantment, all blue creatures get
//! +2/+0.
//! Whenever there are four or more tide counters on this enchantment, remove all tide counters from
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLUE_CREATURES: Objects =
    permanents(Filter::All(&[creature(), Filter::Colors(Colors::BLUE)]));

const TIDE: Amount = Amount::Counters(Objects::This, CounterKind::Tide);

pub static CARD: CardDef =
    Printed::TidalInfluence
        .cast_only_if(&Condition::Not(&exists(&permanents(Filter::Named(
            "Tidal Influence",
        )))))
        .abilities(&[
            Ability::replacing(
                &const { Replacement::enters_with_counters(CounterKind::Tide, &Amount::Fixed(1)) },
            ),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Tide, 1)),
            Ability::static_ability(&LayerSpec {
                affected: BLUE_CREATURES,
                condition: Some(Condition::Compare(
                    TIDE,
                    Comparison::Equal,
                    Amount::Fixed(1),
                )),
                modifications: &[Modification::ModifyPt(-2, 0)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: BLUE_CREATURES,
                condition: Some(Condition::Compare(
                    TIDE,
                    Comparison::Equal,
                    Amount::Fixed(3),
                )),
                modifications: &[Modification::ModifyPt(2, 0)],
            }),
            Ability::triggered(&Trigger::state(&Condition::Compare(
                TIDE,
                Comparison::AtLeast,
                Amount::Fixed(4),
            )))
            .effect(&remove_all_counters_of_kind(
                &Objects::This,
                CounterKind::Tide,
            )),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
