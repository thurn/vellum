// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampart Smasher {R/G}{R/G}{R/G}{R/G}
//! Creature — Giant, 5/5
//!
//! This creature can't be blocked by Knights or Walls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampartSmasher
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Knight),
            Filter::Subtype(Subtype::Wall),
        ])),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
