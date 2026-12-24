// Generated from the card store by `just card header`: notes go below the end marker.
//! Runewing {3}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread e71d07050b86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Runewing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
