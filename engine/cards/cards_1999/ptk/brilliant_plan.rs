// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Plan {4}{U}
//! Sorcery
//!
//! Draw three cards.
// End of the generated card header.
// Phase draft 6b23d09b64f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrilliantPlan
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
