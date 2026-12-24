// Generated from the card store by `just card header`: notes go below the end marker.
//! Returned Reveler {1}{B}
//! Creature — Zombie Satyr, 1/3
//!
//! When this creature dies, each player mills three cards.
// End of the generated card header.
// Provisional (unread 2f3b6dea09c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnedReveler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&mill(each_player(), 3))])
    .card();
