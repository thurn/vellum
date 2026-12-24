// Generated from the card store by `just card header`: notes go below the end marker.
//! Zagoth Triome
//! Land — Swamp Forest Island
//!
//! ({T}: Add {B}, {G}, or {U}.)
//! This land enters tapped.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 10b8c1f97bc7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZagothTriome
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{3}")),
    ])
    .card();
