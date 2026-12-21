// Generated from the card store by `just card header`: notes go below the end marker.
//! Deception {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards.
// End of the generated card header.
// Phase draft 503e347526e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deception
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 2))])
    .card();
