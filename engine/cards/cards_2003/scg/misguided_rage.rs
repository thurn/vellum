// Generated from the card store by `just card header`: notes go below the end marker.
//! Misguided Rage {2}{R}
//! Sorcery
//!
//! Target player sacrifices a permanent of their choice.
// End of the generated card header.
// Phase draft 1bc7ea9b9526: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisguidedRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(target_player(), Filter::Any, 1))])
    .card();
