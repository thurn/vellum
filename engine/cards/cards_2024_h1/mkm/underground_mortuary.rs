// Generated from the card store by `just card header`: notes go below the end marker.
//! Underground Mortuary
//! Land — Swamp Forest
//!
//! ({T}: Add {B} or {G}.)
//! This land enters tapped.
//! When this land enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread 652740388ac7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndergroundMortuary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&surveil(you(), 1)),
    ])
    .card();
