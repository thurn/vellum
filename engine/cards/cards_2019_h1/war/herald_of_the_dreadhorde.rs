// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Dreadhorde {3}{B}
//! Creature — Zombie Warrior, 3/2
//!
//! When this creature dies, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
// End of the generated card header.
// Provisional (unread 7bb1f2247378, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfTheDreadhorde
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&amass(crate::tokens::ZOMBIES, 2))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
