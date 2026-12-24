// Generated from the card store by `just card header`: notes go below the end marker.
//! Ketria Triome
//! Land — Forest Island Mountain
//!
//! ({T}: Add {G}, {U}, or {R}.)
//! This land enters tapped.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread f4f7ce278f61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KetriaTriome
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{3}")),
    ])
    .card();
