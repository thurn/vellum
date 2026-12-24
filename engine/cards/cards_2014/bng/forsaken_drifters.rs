// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Drifters {3}{B}
//! Creature — Zombie, 4/2
//!
//! When this creature dies, mill four cards.
// End of the generated card header.
// Provisional (unread 96f81fd8354e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenDrifters
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&mill(you(), 4))])
    .card();
