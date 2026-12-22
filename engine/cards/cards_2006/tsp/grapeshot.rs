// Generated from the card store by `just card header`: notes go below the end marker.
//! Grapeshot {1}{R}
//! Sorcery
//!
//! Grapeshot deals 1 damage to any target.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Phase draft 36767a8f039d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grapeshot
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::storm(),
    ])
    .card();
