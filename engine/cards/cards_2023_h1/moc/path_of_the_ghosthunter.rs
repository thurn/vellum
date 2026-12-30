// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Ghosthunter {X}{1}{W}
//! Sorcery
//!
//! Create X 1/1 white Spirit creature tokens with flying.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Path of the Ghosthunter
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PathOfTheGhosthunter
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &SPIRIT,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
