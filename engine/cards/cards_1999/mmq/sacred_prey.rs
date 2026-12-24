// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Prey {G}
//! Creature — Horse, 1/1
//!
//! Whenever this creature becomes blocked, you gain 1 life.
// End of the generated card header.
// Provisional (unread 679e98fba5a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredPrey
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&gain_life(you(), 1))])
    .card();
