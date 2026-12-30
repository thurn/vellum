// Generated from the card store by `just card header`: notes go below the end marker.
//! No Quarter {3}{R}
//! Enchantment
//!
//! Whenever a creature becomes blocked by a creature with lesser power, destroy the blocking
//! creature.
//! Whenever a creature blocks a creature with lesser power, destroy the attacking creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature with lesser power": than the creature that the trigger's event names first.
const WEAKER_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::Power,
        Comparison::LessThan,
        StatValue::TriggeringPower,
    ),
]);

pub static CARD: CardDef = Printed::NoQuarter
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::BecomesBlocked {
                        by: Some(&WEAKER_CREATURE),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&destroy(Objects::TriggeredOn)),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Blocks {
                        what: Some(&WEAKER_CREATURE),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&destroy(Objects::TriggeredOn)),
    ])
    .card();
