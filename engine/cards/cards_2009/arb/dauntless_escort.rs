// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Escort {1}{G}{W}
//! Creature — Rhino Soldier, 3/3
//!
//! Sacrifice this creature: Creatures you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 8fc75884a92e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessEscort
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
