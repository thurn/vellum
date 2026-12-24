// Generated from the card store by `just card header`: notes go below the end marker.
//! Savai Crystal {3}
//! Artifact
//!
//! {T}: Add {R}, {W}, or {B}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 901389414aa3, rulings, ui): `just set debt` says what is left to settle.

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
