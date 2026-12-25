// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverbluff Bridge
//! Artifact Land
//!
//! This land enters tapped.
//! Indestructible
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread 7d2f1f2681ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverbluffBridge
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();
