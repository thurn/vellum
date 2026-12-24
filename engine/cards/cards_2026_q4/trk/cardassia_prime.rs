// Generated from the card store by `just card header`: notes go below the end marker.
//! Cardassia Prime
//! Land — Planet
//!
//! This land enters tapped.
//! When this land enters, you gain 1 life.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Provisional (unread 97f12cd4f8b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CardassiaPrime
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();
