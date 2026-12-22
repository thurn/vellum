// Generated from the card store by `just card header`: notes go below the end marker.
//! Tramway Station
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
//! {2}{B}{R}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 1eb33acb73bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TramwayStation
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{B}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
