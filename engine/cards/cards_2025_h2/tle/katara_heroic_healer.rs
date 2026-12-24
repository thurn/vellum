// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, Heroic Healer {4}{W}
//! Legendary Creature — Human Warrior Ally, 2/3
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When Katara enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread ac668ab7d113, rulings, ui): `just set debt` says what is left to settle.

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
