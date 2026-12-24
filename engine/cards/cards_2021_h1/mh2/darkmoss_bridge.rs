// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkmoss Bridge
//! Artifact Land
//!
//! This land enters tapped.
//! Indestructible
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread db5b67bd13d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkmossBridge
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();
