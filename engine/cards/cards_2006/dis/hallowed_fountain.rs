// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Fountain
//! Land — Plains Island
//!
//! ({T}: Add {W} or {U}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Provisional (unread 1c6e8c422562, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallowedFountain
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
    ])
    .card();
