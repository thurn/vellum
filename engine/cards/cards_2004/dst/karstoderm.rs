// Generated from the card store by `just card header`: notes go below the end marker.
//! Karstoderm {2}{G}{G}
//! Creature — Beast, 0/0
//!
//! This creature enters with five +1/+1 counters on it.
//! Whenever an artifact enters, remove a +1/+1 counter from this creature.
// End of the generated card header.
// Provisional (unread e5a5db61f688, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Karstoderm
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&remove_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
