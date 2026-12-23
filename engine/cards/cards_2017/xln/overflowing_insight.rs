// Generated from the card store by `just card header`: notes go below the end marker.
//! Overflowing Insight {4}{U}{U}{U}
//! Sorcery
//!
//! Target player draws seven cards.
// End of the generated card header.
// Phase draft 0648a260d0a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverflowingInsight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 7))])
    .card();
