// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Rot {2}{B}
//! Sorcery
//!
//! Target player discards two cards.
// End of the generated card header.
// Phase draft d3830e237cb9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindRot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();
