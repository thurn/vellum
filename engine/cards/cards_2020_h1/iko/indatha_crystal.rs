// Generated from the card store by `just card header`: notes go below the end marker.
//! Indatha Crystal {3}
//! Artifact
//!
//! {T}: Add {W}, {B}, or {G}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft d7d44e1e0dd5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndathaCrystal
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0101,
            amount: 1,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
