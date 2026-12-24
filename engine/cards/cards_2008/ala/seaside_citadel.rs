// Generated from the card store by `just card header`: notes go below the end marker.
//! Seaside Citadel
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}, {W}, or {U}.
// End of the generated card header.
// Provisional (unread c3d68ce9e5e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasideCitadel
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0011,
            amount: 1,
        }),
    ])
    .card();
