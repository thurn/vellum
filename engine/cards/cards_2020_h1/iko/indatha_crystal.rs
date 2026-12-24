// Generated from the card store by `just card header`: notes go below the end marker.
//! Indatha Crystal {3}
//! Artifact
//!
//! {T}: Add {W}, {B}, or {G}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread d7d44e1e0dd5, rulings, ui): `just set debt` says what is left to settle.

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
