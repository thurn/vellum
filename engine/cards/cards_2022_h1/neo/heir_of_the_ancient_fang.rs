// Generated from the card store by `just card header`: notes go below the end marker.
//! Heir of the Ancient Fang {2}{G}
//! Creature — Snake Samurai, 2/3
//!
//! This creature enters with a +1/+1 counter on it if you control a modified creature. (Equipment,
//! Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (unread aecd0f3082ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeirOfTheAncientFang
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
            Filter::Modified,
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
