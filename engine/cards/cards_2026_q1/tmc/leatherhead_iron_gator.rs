// Generated from the card store by `just card header`: notes go below the end marker.
//! Leatherhead, Iron Gator {5}{G}{G}
//! Legendary Creature — Crocodile Mutant Rogue, 5/5
//!
//! Trample, haste
//! Whenever Leatherhead attacks, put two +1/+1 counters on each creature you control.
// End of the generated card header.
// Phase draft af975c3700da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
