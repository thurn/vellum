// Generated from the card store by `just card header`: notes go below the end marker.
//! Raugrin Crystal {3}
//! Artifact
//!
//! {T}: Add {U}, {R}, or {W}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft c55fc782efa6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaugrinCrystal
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1011,
            amount: 1,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
