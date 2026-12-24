// Generated from the card store by `just card header`: notes go below the end marker.
//! Misty Mountains Raider {4}{R}
//! Creature — Goblin Soldier, 4/4
//!
//! Whenever you attack, amass Goblins 2. (Put two +1/+1 counters on an Army you control. It's also
//! a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
// End of the generated card header.
// Provisional (unread 7b2b017a813a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistyMountainsRaider
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .effect(&amass(crate::tokens::GOBLINS, 2))])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
