// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Runner {2}{R}
//! Creature — Elemental Ox, 5/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread ba27b6d96407, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcRunner
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
