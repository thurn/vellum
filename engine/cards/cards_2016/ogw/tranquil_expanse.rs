// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Expanse
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (unread d4ecd38842da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilExpanse
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
