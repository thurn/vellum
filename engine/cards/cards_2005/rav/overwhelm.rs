// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelm {5}{G}{G}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Creatures you control get +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 1b19c8c729df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overwhelm
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
