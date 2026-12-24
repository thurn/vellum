// Generated from the card store by `just card header`: notes go below the end marker.
//! Ankle Shanker {2}{R}{W}{B}
//! Creature — Goblin Berserker, 2/2
//!
//! Haste
//! Whenever this creature attacks, creatures you control gain first strike and deathtouch until end
//! of turn.
// End of the generated card header.
// Provisional (unread 16024e59a40a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnkleShanker
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(
            Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
