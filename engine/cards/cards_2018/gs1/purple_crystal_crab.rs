// Generated from the card store by `just card header`: notes go below the end marker.
//! Purple-Crystal Crab {1}{U}
//! Creature — Crab, 1/1
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 9fd61c93398d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurpleCrystalCrab
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
