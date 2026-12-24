// Generated from the card store by `just card header`: notes go below the end marker.
//! Dockworker Drone {1}{W}
//! Artifact Creature — Robot, 1/1
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DockworkerDrone
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();
