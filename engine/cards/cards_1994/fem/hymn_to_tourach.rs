// Generated from the card store by `just card header`: notes go below the end marker.
//! Hymn to Tourach {B}{B}
//! Sorcery
//!
//! Target player discards two cards at random.
// End of the generated card header.
// Phase draft 3ec431b43a47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HymnToTourach
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(2)))])
    .card();
