// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Falls
//! Land — Island Mountain
//!
//! ({T}: Add {U} or {R}.)
//! This land enters tapped.
//! When this land enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread 5bd5c055ca08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingFalls
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&surveil(you(), 1)),
    ])
    .card();
