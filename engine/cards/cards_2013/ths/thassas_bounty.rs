// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Bounty {5}{U}
//! Sorcery
//!
//! Draw three cards. Target player mills three cards.
// End of the generated card header.
// Phase draft 49565032003a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassasBounty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[draw(you(), 3), mill(target_player(), 3)]))])
    .card();
