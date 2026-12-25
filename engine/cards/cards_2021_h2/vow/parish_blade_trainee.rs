// Generated from the card store by `just card header`: notes go below the end marker.
//! Parish-Blade Trainee {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (unread 7489bbe46b49, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParishBladeTrainee
    .abilities(&[
        Ability::TRAINING,
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();
