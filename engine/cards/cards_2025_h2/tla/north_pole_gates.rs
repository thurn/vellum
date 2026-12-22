// Generated from the card store by `just card header`: notes go below the end marker.
//! North Pole Gates
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
//! {4}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 61c8423a6788: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorthPoleGates
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
