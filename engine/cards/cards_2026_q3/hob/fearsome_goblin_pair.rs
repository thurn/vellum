// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearsome Goblin Pair {2}{B/R}
//! Creature — Goblin Soldier, 1/1
//!
//! When this creature dies, amass Goblins 4. (Put four +1/+1 counters on an Army you control. It's
//! also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token
//! first.)
// End of the generated card header.
// Provisional (unread a8c517a91ef7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearsomeGoblinPair
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&amass(crate::tokens::GOBLINS, 4))])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
