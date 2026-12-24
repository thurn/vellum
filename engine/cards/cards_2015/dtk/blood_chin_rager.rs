// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood-Chin Rager {1}{B}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks, Warrior creatures you control gain menace until end of turn.
//! (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft ac973a6c5cf8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodChinRager
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Warrior),
        ])),
        &[Modification::AddKeywords(Keywords::MENACE)],
        Duration::EndOfTurn,
    ))])
    .card();
