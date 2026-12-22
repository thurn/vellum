// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, Heroic Healer {4}{W}
//! Legendary Creature — Human Warrior Ally, 2/3
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When Katara enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Phase draft ac668ab7d113: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KataraHeroicHealer
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
