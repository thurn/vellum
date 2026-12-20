// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst of Speed {R}
//! Sorcery
//!
//! Creatures you control gain haste until end of turn. (They can attack and {T} even if they just
//! came under your control.)
// End of the generated card header.
// Phase draft 69315d46bda7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurstOfSpeed
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ))])
    .card();
