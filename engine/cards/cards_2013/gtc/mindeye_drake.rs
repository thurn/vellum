// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindeye Drake {4}{U}
//! Creature — Drake, 2/5
//!
//! Flying
//! When this creature dies, target player mills five cards.
// End of the generated card header.
// Provisional (unread 993961029f55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindeyeDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 5))])
    .card();
