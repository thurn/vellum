// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Enchanter {1}{G}{W}
//! Creature — Satyr Druid, 2/2
//!
//! Whenever you cast an enchantment spell, draw a card.
// End of the generated card header.
// Phase draft a2fbc341c0bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrEnchanter
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&draw(you(), 1))])
    .card();
