// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Phase draft b35a77fc1dd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
