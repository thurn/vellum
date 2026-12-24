// Generated from the card store by `just card header`: notes go below the end marker.
//! Terror of Mount Velus {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! When this creature enters, creatures you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (unread 89bfe1915231, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerrorOfMountVelus
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
