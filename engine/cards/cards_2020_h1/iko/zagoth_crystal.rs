// Generated from the card store by `just card header`: notes go below the end marker.
//! Zagoth Crystal {3}
//! Artifact
//!
//! {T}: Add {B}, {G}, or {U}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft efa4b1ed1799: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZagothCrystal
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0110,
            amount: 1,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
