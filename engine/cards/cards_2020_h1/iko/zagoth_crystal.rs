// Generated from the card store by `just card header`: notes go below the end marker.
//! Zagoth Crystal {3}
//! Artifact
//!
//! {T}: Add {B}, {G}, or {U}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread efa4b1ed1799, rulings, ui): `just set debt` says what is left to settle.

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
