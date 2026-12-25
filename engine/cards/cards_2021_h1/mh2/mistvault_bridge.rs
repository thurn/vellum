// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistvault Bridge
//! Artifact Land
//!
//! This land enters tapped.
//! Indestructible
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread 2b2d0f31cf4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistvaultBridge
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();
