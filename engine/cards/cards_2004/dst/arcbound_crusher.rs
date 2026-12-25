// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Crusher {4}
//! Artifact Creature — Juggernaut, 0/0
//!
//! Trample
//! Whenever another artifact enters, put a +1/+1 counter on this creature.
//! Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1
//! counters on target artifact creature.)
// End of the generated card header.
// Provisional (unread 032ee9dfe9f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundCrusher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::Another(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::modular(1),
        Ability::modular_dies(),
    ])
    .card();
