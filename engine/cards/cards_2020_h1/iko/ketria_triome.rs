// Generated from the card store by `just card header`: notes go below the end marker.
//! Ketria Triome
//! Land — Forest Island Mountain
//!
//! ({T}: Add {G}, {U}, or {R}.)
//! This land enters tapped.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft f4f7ce278f61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
