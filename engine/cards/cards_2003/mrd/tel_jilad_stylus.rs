// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Stylus {1}
//! Artifact
//!
//! {T}: Put target permanent you own on the bottom of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladStylus
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Owned(&Players::You),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
