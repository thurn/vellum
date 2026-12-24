// Generated from the card store by `just card header`: notes go below the end marker.
//! Onulet {3}
//! Artifact Creature — Construct, 2/2
//!
//! When this creature dies, you gain 2 life.
// End of the generated card header.
// Provisional (unread 326cf56a0172, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Onulet
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 2))])
    .card();
