// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotcrown Ghoul {4}{U}
//! Creature — Zombie, 3/3
//!
//! When this creature dies, target player mills five cards.
// End of the generated card header.
// Provisional (unread fa147d3d0bc0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotcrownGhoul
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 5))])
    .card();
