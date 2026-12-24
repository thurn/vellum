// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Freerunner {3}{R}
//! Creature — Goblin Warrior Ally, 3/2
//!
//! Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread ea7251630782, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFreerunner
    .keywords(Keywords::MENACE)
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{1}{R}"))])
    .card();
