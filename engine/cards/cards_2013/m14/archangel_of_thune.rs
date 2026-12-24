// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel of Thune {3}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Whenever you gain life, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread 4c0d987dbc0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchangelOfThune
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
