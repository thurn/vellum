// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunlit Marsh
//! Land — Plains Swamp
//!
//! ({T}: Add {W} or {B}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread b1d374bcf783, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunlitMarsh
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
