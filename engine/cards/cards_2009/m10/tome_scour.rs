// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Scour {U}
//! Sorcery
//!
//! Target player mills five cards.
// End of the generated card header.
// Phase draft 16cdd7ef0d3e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeScour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 5))])
    .card();
