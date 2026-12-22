// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Thief {1}{U}
//! Creature — Human Rogue, 1/1
//!
//! Flying
//! When this creature enters, look at target player's hand.
// End of the generated card header.
// Phase draft fd0703b8eafb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IngeniousThief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
