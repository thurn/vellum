// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimney Imp {4}{B}
//! Creature — Imp, 1/2
//!
//! Flying
//! When this creature dies, target opponent puts a card from their hand on top of their library.
// End of the generated card header.
// Provisional (unread b7ad3d7befc1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimneyImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&put_back(target_player(), 1))])
    .card();
