// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Cloak {2}{G}
//! Sorcery
//!
//! Green creatures you control gain forestwalk until end of turn. (They can't be blocked as long as
//! defending player controls a Forest.)
// End of the generated card header.
// Phase draft 2613b573c5a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesCloak
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        &[Modification::AddKeywords(Keywords::FORESTWALK)],
        Duration::EndOfTurn,
    ))])
    .card();
