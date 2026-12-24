// Generated from the card store by `just card header`: notes go below the end marker.
//! Misty Palms Oasis
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
//! {4}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread 95be9113b774, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistyPalmsOasis
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
