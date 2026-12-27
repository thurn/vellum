// Generated from the card store by `just card header`: notes go below the end marker.
//! Rivals' Duel {3}{R}
//! Sorcery
//!
//! Choose two target creatures that share no creature types. Those creatures fight each other.
//! (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RivalsDuel
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::exactly(2, TargetKind::Permanent, creature()).sharing_no_creature_type(),
        )
        .effect(&fight(target(), target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
