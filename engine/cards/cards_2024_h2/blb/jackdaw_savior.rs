// Generated from the card store by `just card header`: notes go below the end marker.
//! Jackdaw Savior {2}{W}
//! Creature — Bird Cleric, 3/1
//!
//! Flying
//! Whenever this creature or another creature you control with flying dies, return another target
//! creature card with lesser mana value from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "This creature or another creature you control with flying dies".
const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::All(&[
        creature(),
        yours(),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::JackdawSavior
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&DIES)
        .target(
            &TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
                ),
            ]))
            .other_than_that(),
        )
        .effect(&return_to_battlefield(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
