// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiration {3}{U}
//! Instant
//!
//! Target player draws two cards.
// End of the generated card header.
// Phase draft 89c34cf7e60a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Inspiration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 2))])
    .card();
