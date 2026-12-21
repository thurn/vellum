// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind of Thought {1}{U}{R}{W}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, draw a card.
// End of the generated card header.
// Phase draft a10635b2d050: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindOfThought
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&draw(you(), 1)),
    ])
    .card();
