// Generated from the card store by `just card header`: notes go below the end marker.
//! Lapse of Certainty {2}{W}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, put it on top of its owner's library
//! instead of into that player's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LapseOfCertainty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter_to_top_of_library(target()))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
