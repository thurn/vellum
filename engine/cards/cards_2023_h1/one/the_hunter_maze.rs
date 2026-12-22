// Generated from the card store by `just card header`: notes go below the end marker.
//! The Hunter Maze
//! Land — Sphere
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {1}{G}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft df7375453812: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheHunterMaze
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
