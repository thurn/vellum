// Generated from the card store by `just card header`: notes go below the end marker.
//! Warmth {1}{W}
//! Enchantment
//!
//! Whenever an opponent casts a red spell, you gain 2 life.
// End of the generated card header.
// Phase draft 0337a0332df2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Warmth
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Colors(Colors::RED),
    ))
    .effect(&gain_life(you(), 2))])
    .card();
