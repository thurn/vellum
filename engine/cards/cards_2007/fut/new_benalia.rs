// Generated from the card store by `just card header`: notes go below the end marker.
//! New Benalia
//! Land
//!
//! This land enters tapped.
//! When this land enters, scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread c8d142912c77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NewBenalia
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
