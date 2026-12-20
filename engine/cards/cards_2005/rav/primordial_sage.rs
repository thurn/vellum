// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Sage {4}{G}{G}
//! Creature — Spirit, 4/5
//!
//! Whenever you cast a creature spell, you may draw a card.
// End of the generated card header.
// Phase draft 308cdfc8acb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimordialSage
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
