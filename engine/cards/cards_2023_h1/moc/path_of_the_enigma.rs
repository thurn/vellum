// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Enigma {4}{U}
//! Sorcery
//!
//! Target player draws four cards.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathOfTheEnigma
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
