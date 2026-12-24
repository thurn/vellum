// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin-town Flunkies {1}{R}
//! Creature — Goblin Soldier, 1/1
//!
//! Haste
//! When this creature enters, amass Goblins 1. (Put a +1/+1 counter on an Army you control. It's
//! also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token
//! first.)
// End of the generated card header.
// Provisional (unread f2b6b4be38c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTownFlunkies
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&amass(crate::tokens::GOBLINS, 1))])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
