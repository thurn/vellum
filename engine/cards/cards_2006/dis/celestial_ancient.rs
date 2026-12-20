// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Ancient {3}{W}{W}
//! Creature — Elemental, 3/3
//!
//! Flying
//! Whenever you cast an enchantment spell, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft 33dcbd355753: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialAncient
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
