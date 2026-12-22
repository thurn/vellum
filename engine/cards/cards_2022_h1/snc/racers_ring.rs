// Generated from the card store by `just card header`: notes go below the end marker.
//! Racers' Ring
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
//! {2}{R}{G}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 7483f22903ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RacersRing
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{R}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
