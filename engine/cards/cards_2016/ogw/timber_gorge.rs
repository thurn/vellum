// Generated from the card store by `just card header`: notes go below the end marker.
//! Timber Gorge
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread f1eb7f968b53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberGorge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
