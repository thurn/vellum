// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Recall {U}
//! Instant
//!
//! Target player draws three cards.
// End of the generated card header.
// Phase draft 8194b4a17bca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralRecall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 3))])
    .card();
