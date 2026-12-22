// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Phase draft e2128c72e2ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();
