// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Shrine
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}, {G}, or {W}.
// End of the generated card header.
// Provisional (unread 0dc0cbde2376, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleShrine
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1001,
            amount: 1,
        }),
    ])
    .card();
