// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood-Chin Rager {1}{B}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks, Warrior creatures you control gain menace until end of turn.
//! (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread ac973a6c5cf8, rulings, ui): `just set debt` says what is left to settle.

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
