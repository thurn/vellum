// Generated from the card store by `just card header`: notes go below the end marker.
//! Leatherhead, Iron Gator {5}{G}{G}
//! Legendary Creature — Crocodile Mutant Rogue, 5/5
//!
//! Trample, haste
//! Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (unread af975c3700da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeatherheadIronGator
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[whenever_attacks(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        2,
    ))])
    .card();
