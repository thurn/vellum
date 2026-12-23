// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidda Daredevil {1}{R}
//! Creature — Goblin Artificer, 2/1
//!
//! Sacrifice an artifact: This creature gains haste until end of turn.
// End of the generated card header.
// Phase draft 0783437e7a79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxiddaDaredevil
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
