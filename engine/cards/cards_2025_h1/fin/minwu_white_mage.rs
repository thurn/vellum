// Generated from the card store by `just card header`: notes go below the end marker.
//! Minwu, White Mage {3}{W}{W}
//! Legendary Creature — Human Cleric, 3/3
//!
//! Vigilance, lifelink
//! Whenever you gain life, put a +1/+1 counter on each Cleric you control.
// End of the generated card header.
// Phase draft c0c7331afdfa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinwuWhiteMage
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
