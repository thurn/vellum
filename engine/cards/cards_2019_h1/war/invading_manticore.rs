// Generated from the card store by `just card header`: notes go below the end marker.
//! Invading Manticore {5}{R}
//! Creature — Zombie Manticore, 4/5
//!
//! When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
// End of the generated card header.
// Provisional (unread 4d72227f194e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvadingManticore
    .abilities(&[when_enters(&amass(crate::tokens::ZOMBIES, 2))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
