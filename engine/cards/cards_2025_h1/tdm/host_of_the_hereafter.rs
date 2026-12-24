// Generated from the card store by `just card header`: notes go below the end marker.
//! Host of the Hereafter {2}{B}{G}
//! Creature — Zombie Warlock, 2/2
//!
//! This creature enters with two +1/+1 counters on it.
//! Whenever this creature or another creature you control dies, if it had counters on it, put its
//! counters on up to one target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HostOfTheHereafter
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::ThisOr(creature_you_control()),
                )
            },
        )
        .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&put_counters_of(Objects::TriggeredOn, target())),
    ])
    .card();
