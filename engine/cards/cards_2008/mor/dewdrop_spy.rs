// Generated from the card store by `just card header`: notes go below the end marker.
//! Dewdrop Spy {1}{U}{U}
//! Creature — Faerie Rogue, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, look at the top card of target player's library.
// End of the generated card header.
// Provisional (unread 36cbd4ea3e5e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DewdropSpy
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&look_at(you(), top_of_library(&target_player(), 1)))])
    .card();
