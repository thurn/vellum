// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirebluff Canal
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread 1f5e676afa12, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpirebluffCanal
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();
