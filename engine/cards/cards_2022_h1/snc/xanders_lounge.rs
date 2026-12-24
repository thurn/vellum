// Generated from the card store by `just card header`: notes go below the end marker.
//! Xander's Lounge
//! Land — Island Swamp Mountain
//!
//! ({T}: Add {U}, {B}, or {R}.)
//! This land enters tapped.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 16cd6019eda0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XandersLounge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{3}")),
    ])
    .card();
