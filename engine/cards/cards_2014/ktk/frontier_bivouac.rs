// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Bivouac
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}, {U}, or {R}.
// End of the generated card header.
// Provisional (unread a93353b34e6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierBivouac
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1010,
            amount: 1,
        }),
    ])
    .card();
