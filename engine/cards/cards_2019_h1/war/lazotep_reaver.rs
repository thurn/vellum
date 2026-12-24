// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazotep Reaver {1}{B}
//! Creature — Zombie Beast, 1/2
//!
//! When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
// End of the generated card header.
// Provisional (unread fbc2afddafe0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LazotepReaver
    .abilities(&[when_enters(&amass(crate::tokens::ZOMBIES, 1))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
