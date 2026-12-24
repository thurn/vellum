// Generated from the card store by `just card header`: notes go below the end marker.
//! Drossforge Bridge
//! Artifact Land
//!
//! This land enters tapped.
//! Indestructible
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread 043e07472c9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossforgeBridge
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
