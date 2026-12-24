// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Monastery
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}, {R}, or {W}.
// End of the generated card header.
// Provisional (unread 5e4c087f1a67, rulings, ui): `just set debt` says what is left to settle.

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
