// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Initiate {R}
//! Creature — Zombie Warrior, 1/1
//!
//! First strike
//! When this creature dies, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also
//! a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread ba924600231f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimInitiate
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&amass(crate::tokens::ZOMBIES, 1))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
