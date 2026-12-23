// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyreheart Wolf {2}{R}
//! Creature — Wolf, 1/1
//!
//! Whenever this creature attacks, creatures you control gain menace until end of turn. (They can't
//! be blocked except by two or more creatures.)
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft aa950c678300: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreheartWolf
    .abilities(&[
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        )),
        Ability::undying(),
    ])
    .card();
