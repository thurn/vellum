// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattered Mummy {1}{B}
//! Creature — Zombie Jackal, 1/2
//!
//! When this creature dies, each opponent loses 2 life.
// End of the generated card header.
// Provisional (unread e87a1de2acf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TatteredMummy
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_opponent(), 2))])
    .card();
