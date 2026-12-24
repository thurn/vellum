// Generated from the card store by `just card header`: notes go below the end marker.
//! Foggy Bottom Swamp
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
//! {4}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread d267b65f9d84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoggyBottomSwamp
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
