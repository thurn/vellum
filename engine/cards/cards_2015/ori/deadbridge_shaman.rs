// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadbridge Shaman {2}{B}
//! Creature — Elf Shaman, 3/1
//!
//! When this creature dies, target opponent discards a card.
// End of the generated card header.
// Phase draft 9e6076f38fb2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadbridgeShaman
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
