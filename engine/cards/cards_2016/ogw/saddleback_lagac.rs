// Generated from the card store by `just card header`: notes go below the end marker.
//! Saddleback Lagac {3}{G}
//! Creature — Lizard, 3/1
//!
//! When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target
//! creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaddlebackLagac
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
