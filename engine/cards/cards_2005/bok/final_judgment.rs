// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Judgment {4}{W}{W}
//! Sorcery
//!
//! Exile all creatures.
// End of the generated card header.
// Phase draft 1644c2f3bb07: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalJudgment
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::Types(Types::CREATURE))))])
    .card();
