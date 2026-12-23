// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyra, Archangel of Dawn {2}{W}
//! Legendary Creature — Angel Knight, 3/3
//!
//! Flying
//! Whenever you gain life, put a +1/+1 counter on each Angel you control.
// End of the generated card header.
// Phase draft 504b5fb47a69: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LyraArchangelOfDawn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Angel),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
