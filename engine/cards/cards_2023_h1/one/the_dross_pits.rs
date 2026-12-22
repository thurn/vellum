// Generated from the card store by `just card header`: notes go below the end marker.
//! The Dross Pits
//! Land — Sphere
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {1}{B}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft c8361310ec32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDrossPits
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
