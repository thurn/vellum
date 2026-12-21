// Generated from the card store by `just card header`: notes go below the end marker.
//! Weight of Memory {3}{U}{U}
//! Sorcery
//!
//! Draw three cards. Target player mills three cards.
// End of the generated card header.
// Phase draft fa1b869c7d9c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeightOfMemory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[draw(you(), 3), mill(target_player(), 3)]))])
    .card();
