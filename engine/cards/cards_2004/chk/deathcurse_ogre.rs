// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcurse Ogre {5}{B}
//! Creature — Ogre Warrior, 3/3
//!
//! When this creature dies, each player loses 3 life.
// End of the generated card header.
// Provisional (unread 225b017fa0f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcurseOgre
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_player(), 3))])
    .card();
