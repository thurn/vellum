// Generated from the card store by `just card header`: notes go below the end marker.
//! The Hunter Maze
//! Land — Sphere
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {1}{G}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread df7375453812, rulings, ui): `just set debt` says what is left to settle.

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
