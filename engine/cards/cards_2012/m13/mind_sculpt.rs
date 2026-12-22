// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Sculpt {1}{U}
//! Sorcery
//!
//! Target opponent mills seven cards.
// End of the generated card header.
// Phase draft 70dae2f1359a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSculpt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&mill(target_player(), 7))])
    .card();
