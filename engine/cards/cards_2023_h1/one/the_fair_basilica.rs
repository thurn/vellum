// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fair Basilica
//! Land — Sphere
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {1}{W}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread 8f7a4f942079, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFairBasilica
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
