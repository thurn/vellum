// Generated from the card store by `just card header`: notes go below the end marker.
//! Commercial District
//! Land — Mountain Forest
//!
//! ({T}: Add {R} or {G}.)
//! This land enters tapped.
//! When this land enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread 7f1f23fb4cbd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommercialDistrict
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&surveil(you(), 1)),
    ])
    .card();
