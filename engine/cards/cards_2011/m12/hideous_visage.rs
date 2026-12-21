// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous Visage {2}{B}
//! Sorcery
//!
//! Creatures you control gain intimidate until end of turn. (Each of those creatures can't be
//! blocked except by artifact creatures and/or creatures that share a color with it.)
// End of the generated card header.
// Phase draft c07d4ceac5f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HideousVisage
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        Duration::EndOfTurn,
    ))])
    .card();
