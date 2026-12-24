// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyra, Archangel of Dawn {2}{W}
//! Legendary Creature — Angel Knight, 3/3
//!
//! Flying
//! Whenever you gain life, put a +1/+1 counter on each Angel you control.
// End of the generated card header.
// Provisional (unread 504b5fb47a69, rulings, ui): `just set debt` says what is left to settle.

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
