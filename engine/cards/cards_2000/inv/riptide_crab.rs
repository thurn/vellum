// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Crab {1}{W}{U}
//! Creature — Crab, 1/3
//!
//! Vigilance
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread e1722b3bbe1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideCrab
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
