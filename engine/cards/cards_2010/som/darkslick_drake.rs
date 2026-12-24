// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkslick Drake {2}{U}{U}
//! Creature — Phyrexian Drake, 2/4
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 06e003f70757, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkslickDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
