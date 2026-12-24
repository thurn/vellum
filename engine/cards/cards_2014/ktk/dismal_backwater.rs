// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismal Backwater
//! Land
//!
//! This land enters tapped.
//! When this land enters, you gain 1 life.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread cb86d3e844a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DismalBackwater
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();
