// Generated from the card store by `just card header`: notes go below the end marker.
//! Star Pupil {W}
//! Creature — Human Wizard, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (unread ff43544d15b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarPupil
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();
