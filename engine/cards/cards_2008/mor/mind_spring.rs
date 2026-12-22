// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Spring {X}{U}{U}
//! Sorcery
//!
//! Draw X cards.
// End of the generated card header.
// Phase draft 0e290abfa7d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSpring
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();
