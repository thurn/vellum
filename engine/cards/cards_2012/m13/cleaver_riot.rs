// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleaver Riot {4}{R}
//! Sorcery
//!
//! Creatures you control gain double strike until end of turn. (They deal both first-strike and
//! regular combat damage.)
// End of the generated card header.
// Provisional (unread d5ac59c21c6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleaverRiot
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
