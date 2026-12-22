// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Phase draft 41266562da5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();
