// Generated from the card store by `just card header`: notes go below the end marker.
//! Treno, Dark City
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread 808a27d109fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrenoDarkCity
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();
