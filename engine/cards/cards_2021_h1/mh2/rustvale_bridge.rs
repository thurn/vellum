// Generated from the card store by `just card header`: notes go below the end marker.
//! Rustvale Bridge
//! Artifact Land
//!
//! This land enters tapped.
//! Indestructible
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread d7c7e8398fcf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustvaleBridge
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();
