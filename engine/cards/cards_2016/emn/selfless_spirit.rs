// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Spirit {1}{W}
//! Creature — Spirit Cleric, 2/1
//!
//! Flying
//! Sacrifice this creature: Creatures you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (unread b45da388ada9, rulings, ui): `just set debt` says what is left to settle.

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
