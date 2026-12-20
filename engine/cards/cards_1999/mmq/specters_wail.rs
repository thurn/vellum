// Generated from the card store by `just card header`: notes go below the end marker.
//! Specter's Wail {1}{B}
//! Sorcery
//!
//! Target player discards a card at random.
// End of the generated card header.
// Phase draft eec0d8d3c0eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectersWail
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
