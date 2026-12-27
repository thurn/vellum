// Generated from the card store by `just card header`: notes go below the end marker.
//! Relief Captain {2}{W}{W}
//! Creature — Kor Knight Ally, 3/2
//!
//! When this creature enters, support 3. (Put a +1/+1 counter on each of up to three other target
//! creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReliefCaptain
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to(3, TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
