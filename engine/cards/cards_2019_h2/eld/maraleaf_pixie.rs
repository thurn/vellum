// Generated from the card store by `just card header`: notes go below the end marker.
//! Maraleaf Pixie {G}{U}
//! Creature — Faerie, 2/2
//!
//! Flying
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Phase draft fff5c9984b20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraleafPixie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0010,
        amount: 1,
    })])
    .card();
