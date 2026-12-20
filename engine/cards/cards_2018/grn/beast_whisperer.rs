// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Whisperer {2}{G}{G}
//! Creature — Elf Druid, 2/3
//!
//! Whenever you cast a creature spell, draw a card.
// End of the generated card header.
// Phase draft 0f3e97ea608c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastWhisperer
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&draw(you(), 1))])
    .card();
