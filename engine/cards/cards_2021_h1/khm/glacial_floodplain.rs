// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Floodplain
//! Snow Land — Plains Island
//!
//! ({T}: Add {W} or {U}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 7c84382cc447, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialFloodplain
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
