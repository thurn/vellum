// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Freerunner {3}{R}
//! Creature — Goblin Warrior Ally, 3/2
//!
//! Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft ea7251630782: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFreerunner
    .keywords(Keywords::MENACE)
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{1}{R}"))])
    .card();
