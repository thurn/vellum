// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyoshi Village
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
//! {4}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 80dbef85e09a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyoshiVillage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
