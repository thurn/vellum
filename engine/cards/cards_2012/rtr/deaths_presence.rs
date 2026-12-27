// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's Presence {5}{G}
//! Enchantment
//!
//! Whenever a creature you control dies, put X +1/+1 counters on target creature you control, where
//! X is the power of the creature that died.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathsPresence
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(creature_you_control()),
            )
        },
    )
    .target(&TargetSpec::permanent(creature_you_control()))
    .effect(&Effect::AddCounters {
        objects: target(),
        kind: CounterKind::PlusOne,
        count: Amount::Power(Objects::TriggeredOn),
    })])
    .card();
