// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharlayan, Nation of Scholars
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (unread bb98ed202f38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharlayanNationOfScholars
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();
