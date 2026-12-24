// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabira Crossroads
//! Land
//!
//! This land enters tapped.
//! When this land enters, you gain 2 life.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 5acd95bcef5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KabiraCrossroads
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
