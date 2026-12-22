// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Warlord {4}{R}
//! Creature — Human Soldier, 3/3
//!
//! First strike
//! Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 0626460deebe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeWarlord
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
