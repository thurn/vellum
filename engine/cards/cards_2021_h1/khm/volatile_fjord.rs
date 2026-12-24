// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Fjord
//! Snow Land — Island Mountain
//!
//! ({T}: Add {U} or {R}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 3656c4b4d7d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolatileFjord
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
