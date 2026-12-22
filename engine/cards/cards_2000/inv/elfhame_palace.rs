// Generated from the card store by `just card header`: notes go below the end marker.
//! Elfhame Palace
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Phase draft 52edaa6fc96f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElfhamePalace
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
