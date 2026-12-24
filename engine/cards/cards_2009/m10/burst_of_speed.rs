// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst of Speed {R}
//! Sorcery
//!
//! Creatures you control gain haste until end of turn. (They can attack and {T} even if they just
//! came under your control.)
// End of the generated card header.
// Provisional (unread 69315d46bda7, rulings, ui): `just set debt` says what is left to settle.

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
