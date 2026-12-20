// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhart Geist {1}{W}
//! Creature — Spirit Warlock, 1/3
//!
//! Whenever you cast an enchantment spell, you gain 2 life.
// End of the generated card header.
// Phase draft d0ad6efd657d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnhartGeist
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&gain_life(you(), 2))])
    .card();
