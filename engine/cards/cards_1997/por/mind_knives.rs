// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Knives {1}{B}
//! Sorcery
//!
//! Target opponent discards a card at random.
// End of the generated card header.
// Phase draft 829107c807dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindKnives
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
