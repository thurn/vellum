// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Monastery
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}, {R}, or {W}.
// End of the generated card header.
// Phase draft 5e4c087f1a67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticMonastery
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1011,
            amount: 1,
        }),
    ])
    .card();
