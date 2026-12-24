// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandsteppe Citadel
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}, {B}, or {G}.
// End of the generated card header.
// Provisional (unread 62fc11090356, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandsteppeCitadel
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0101,
            amount: 1,
        }),
    ])
    .card();
