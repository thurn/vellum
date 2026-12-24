// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Lands
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}, {R}, or {G}.
// End of the generated card header.
// Provisional (unread 4d57c48fb459, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageLands
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1100,
            amount: 1,
        }),
    ])
    .card();
