// Generated from the card store by `just card header`: notes go below the end marker.
//! Groundbreaker {G}{G}{G}
//! Creature — Elemental, 6/1
//!
//! Trample, haste
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 3b191d306a94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Groundbreaker
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
