// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Farseer {1}{W}
//! Creature — Bird Soldier, 1/1
//!
//! Flying
//! Whenever a permanent is turned face up, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 8f587260fc35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenFarseer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::TurnedFaceUp,
                vellum_card::Subject::A(Filter::Any),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
