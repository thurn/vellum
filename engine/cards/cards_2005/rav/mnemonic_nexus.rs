// Generated from the card store by `just card header`: notes go below the end marker.
//! Mnemonic Nexus {3}{U}
//! Instant
//!
//! Each player shuffles their graveyard into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MnemonicNexus
    .abilities(&[Ability::spell().effect(&shuffle_into(
        each_player(),
        cards_in(Zone::Graveyard, &Players::EachPlayer, Filter::Any),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
