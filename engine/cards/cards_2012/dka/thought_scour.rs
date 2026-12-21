// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Scour {U}
//! Instant
//!
//! Target player mills two cards.
//! Draw a card.
// End of the generated card header.
// Phase draft b28ddbe42af3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtScour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 2), draw(you(), 1)]))])
    .card();
