// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyreheart Wolf {2}{R}
//! Creature — Wolf, 1/1
//!
//! Whenever this creature attacks, creatures you control gain menace until end of turn. (They can't
//! be blocked except by two or more creatures.)
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread aa950c678300, rulings, ui): `just set debt` says what is left to settle.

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
