// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Fountain
//! Land — Plains Island
//!
//! ({T}: Add {W} or {U}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Phase draft 1c6e8c422562: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallowedFountain
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
    ])
    .card();
