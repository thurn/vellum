// Generated from the card store by `just card header`: notes go below the end marker.
//! Ketria Crystal {3}
//! Artifact
//!
//! {T}: Add {G}, {U}, or {R}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread b105b15f85d8, rulings, ui): `just set debt` says what is left to settle.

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
