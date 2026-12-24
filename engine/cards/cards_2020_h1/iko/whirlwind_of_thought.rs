// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind of Thought {1}{U}{R}{W}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, draw a card.
// End of the generated card header.
// Provisional (unread a10635b2d050, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindOfThought
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&draw(you(), 1)),
    ])
    .card();
