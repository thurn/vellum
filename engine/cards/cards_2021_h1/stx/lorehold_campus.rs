// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Campus
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
//! {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 8262467e5e7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreholdCampus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .card();
