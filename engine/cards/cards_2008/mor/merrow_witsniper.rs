// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Witsniper {U}
//! Creature — Merfolk Rogue, 1/1
//!
//! When this creature enters, target player mills a card.
// End of the generated card header.
// Phase draft 825ab18c0bbb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowWitsniper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 1))])
    .card();
