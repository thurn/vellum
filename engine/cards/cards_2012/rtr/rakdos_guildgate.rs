// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Phase draft 51c7d5806a2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
