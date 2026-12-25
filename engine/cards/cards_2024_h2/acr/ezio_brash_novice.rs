// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezio, Brash Novice {1}{R/W}
//! Legendary Creature — Human, 1/1
//!
//! Whenever Ezio attacks, put a +1/+1 counter on it.
//! As long as Ezio has two or more counters on it, it has first strike and is an Assassin in
//! addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EzioBrashNovice
    .abilities(&[
        whenever_attacks(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::AllCounters(&Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddSubtype(Subtype::Assassin),
            ],
        }),
    ])
    .card();
