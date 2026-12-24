// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Mansion
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
//! {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 122d79fac9a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageMansion
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
    ])
    .card();
