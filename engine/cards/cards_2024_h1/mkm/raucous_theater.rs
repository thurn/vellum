// Generated from the card store by `just card header`: notes go below the end marker.
//! Raucous Theater
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
//! This land enters tapped.
//! When this land enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread e329a782c2b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaucousTheater
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&surveil(you(), 1)),
    ])
    .card();
