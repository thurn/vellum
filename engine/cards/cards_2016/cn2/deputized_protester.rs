// Generated from the card store by `just card header`: notes go below the end marker.
//! Deputized Protester {2}{R}
//! Creature — Human Warrior, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeputizedProtester
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::MELEE])
    .card();
