// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Shatter {1}{U}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Counter target spell. If that spell is countered this way, exile it instead of putting it into
//! its owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidShatter
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter_and_exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
