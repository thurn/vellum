// Generated from the card store by `just card header`: notes go below the end marker.
//! Armament Corps {2}{W}{B}{G}
//! Creature — Human Soldier, 4/4
//!
//! When this creature enters, distribute two +1/+1 counters among one or two target creatures you
//! control.
// End of the generated card header.
// Phase draft d366002cd7c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmamentCorps
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .range(1, 2),
        )
        .effect(&distribute_counters(CounterKind::PlusOne, 2))])
    .card();
