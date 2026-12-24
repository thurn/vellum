// Generated from the card store by `just card header`: notes go below the end marker.
//! Oculus {1}{U}
//! Creature — Phyrexian Homunculus, 1/1
//!
//! When this creature dies, you may draw a card.
// End of the generated card header.
// Provisional (unread 2cf86d755b67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oculus
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(you(), &draw(you(), 1)))])
    .card();
