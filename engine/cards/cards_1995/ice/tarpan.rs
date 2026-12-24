// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarpan {G}
//! Creature — Horse, 1/1
//!
//! When this creature dies, you gain 1 life.
// End of the generated card header.
// Provisional (unread 94c601d8e712, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tarpan
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();
