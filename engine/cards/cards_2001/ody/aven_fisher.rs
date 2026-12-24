// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Fisher {3}{U}
//! Creature — Bird Soldier, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature dies, you may draw a card.
// End of the generated card header.
// Provisional (unread 455fa5f74027, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenFisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(you(), &draw(you(), 1)))])
    .card();
