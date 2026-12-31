// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Singularity {3}{W}
//! World Enchantment
//!
//! When this enchantment enters, destroy each permanent with the same name as another permanent,
//! except for basic lands. They can't be regenerated.
//! Whenever a permanent other than a basic land enters, destroy all other permanents with that
//! name. They can't be regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const NOT_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Types(Types::LAND),
]));

const ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(NOT_BASIC_LAND));

pub static CARD: CardDef = Printed::EyeOfSingularity
    .abilities(&[
        when_enters(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::SharesNameWithAnother(&Filter::Any),
            NOT_BASIC_LAND,
        ])))),
        Ability::triggered(&ENTERS).effect(&destroy_without_regeneration(permanents(Filter::All(
            &[
                Filter::SameNameAs(&Objects::TriggeredOn),
                Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
            ],
        )))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
