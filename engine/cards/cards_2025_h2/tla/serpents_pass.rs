// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent's Pass
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
//! {4}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread 1d61f33d548d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentsPass
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
