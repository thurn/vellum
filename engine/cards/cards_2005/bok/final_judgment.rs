// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Judgment {4}{W}{W}
//! Sorcery
//!
//! Exile all creatures.
// End of the generated card header.
// Provisional (unread 1644c2f3bb07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalJudgment
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::Types(Types::CREATURE))))])
    .card();
