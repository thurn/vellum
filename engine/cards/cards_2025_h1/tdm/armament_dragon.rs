// Generated from the card store by `just card header`: notes go below the end marker.
//! Armament Dragon {3}{W}{B}{G}
//! Creature — Dragon, 3/4
//!
//! Flying
//! When this creature enters, distribute three +1/+1 counters among one, two, or three target
//! creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmamentDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .range(1, 3),
        )
        .effect(&distribute_counters(CounterKind::PlusOne, 3))])
    .card();
