// Generated from the card store by `just card header`: notes go below the end marker.
//! Peek {U}
//! Instant
//!
//! Look at target player's hand.
//! Draw a card.
// End of the generated card header.
// Phase draft 51838ccc4211: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Peek
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            draw(you(), 1),
        ]))])
    .card();
