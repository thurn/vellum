// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Spirit {1}{W}
//! Creature — Spirit Cleric, 2/1
//!
//! Flying
//! Sacrifice this creature: Creatures you control gain indestructible until end of turn.
// End of the generated card header.
// Phase draft b45da388ada9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelflessSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
