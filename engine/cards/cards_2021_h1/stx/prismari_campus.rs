// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari Campus
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
//! {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 375a17ec5f1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismariCampus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .card();
