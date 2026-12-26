// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatist's Puppet {4}
//! Artifact Creature — Construct, 2/4
//!
//! When this creature enters, for each kind of counter on target permanent, put another counter of
//! that kind on it or remove one from it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DramatistsPuppet
    .abilities(&[
        when_enters(&Effect::Choice(ChoiceEffect::AdjustEachCounterKind {
            on: target(),
        }))
        .target(&TargetSpec::permanent(Filter::Any)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
