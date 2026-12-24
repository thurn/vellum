// Generated from the card store by `just card header`: notes go below the end marker.
//! Easterling Vanguard {1}{B}
//! Creature — Human Warrior, 2/1
//!
//! When this creature dies, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an
//! Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (unread 312fd3da6769, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EasterlingVanguard
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&amass(crate::tokens::ORCS, 1))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
