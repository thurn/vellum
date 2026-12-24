// Generated from the card store by `just card header`: notes go below the end marker.
//! Enatu Golem {6}
//! Artifact Creature — Golem, 3/5
//!
//! When this creature dies, you gain 4 life.
// End of the generated card header.
// Provisional (unread faed7f5a8611, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnatuGolem
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 4))])
    .card();
