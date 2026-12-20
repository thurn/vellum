// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilfered Plans {1}{U}{B}
//! Sorcery
//!
//! Target player mills two cards. Draw two cards.
// End of the generated card header.
// Phase draft e8b17a8cc739: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilferedPlans
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 2), draw(you(), 2)]))])
    .card();
