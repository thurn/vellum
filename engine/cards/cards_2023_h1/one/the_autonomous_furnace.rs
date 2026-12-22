// Generated from the card store by `just card header`: notes go below the end marker.
//! The Autonomous Furnace
//! Land — Sphere
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {1}{R}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 3ce16210428d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheAutonomousFurnace
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
