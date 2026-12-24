// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Chasm
//! Snow Land — Swamp Forest
//!
//! ({T}: Add {B} or {G}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread f55d0f912664, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandChasm
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
