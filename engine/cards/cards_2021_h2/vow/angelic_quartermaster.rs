// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Quartermaster {3}{W}{W}
//! Creature — Angel Soldier, 3/3
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on each of up to two other target creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicQuartermaster
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
