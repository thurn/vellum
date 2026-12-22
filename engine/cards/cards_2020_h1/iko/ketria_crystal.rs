// Generated from the card store by `just card header`: notes go below the end marker.
//! Ketria Crystal {3}
//! Artifact
//!
//! {T}: Add {G}, {U}, or {R}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft b105b15f85d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KetriaCrystal
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1010,
            amount: 1,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
