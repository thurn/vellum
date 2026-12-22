// Generated from the card store by `just card header`: notes go below the end marker.
//! Savai Crystal {3}
//! Artifact
//!
//! {T}: Add {R}, {W}, or {B}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 901389414aa3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavaiCrystal
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1101,
            amount: 1,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
