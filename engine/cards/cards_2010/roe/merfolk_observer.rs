// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Observer {1}{U}
//! Creature — Merfolk Rogue, 2/1
//!
//! When this creature enters, look at the top card of target player's library.
// End of the generated card header.
// Provisional (unread 6c062357522e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkObserver
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&look_at(you(), top_of_library(&target_player(), 1)))])
    .card();
