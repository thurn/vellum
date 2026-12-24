// Generated from the card store by `just card header`: notes go below the end marker.
//! Bothersome Noisemaker {1}{R}
//! Creature — Goblin Bard, 2/2
//!
//! Whenever you cast a noncreature spell, amass Goblins 1. (Put a +1/+1 counter on an Army you
//! control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army
//! creature token first.)
// End of the generated card header.
// Provisional (unread 2385cfbcabe6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BothersomeNoisemaker
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&amass(crate::tokens::GOBLINS, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
