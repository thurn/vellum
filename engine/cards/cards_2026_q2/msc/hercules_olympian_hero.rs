// Generated from the card store by `just card header`: notes go below the end marker.
//! Hercules, Olympian Hero {3}{W}{W}
//! Legendary Creature — Demigod Warrior Hero, 3/3
//!
//! Whenever Hercules attacks, put a +1/+1 counter on him. He gains indestructible until end of
//! turn.
//! Whenever Hercules is dealt damage for the first time each turn, put that many +1/+1 counters on
//! him. (He must survive the damage to get the counters.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerculesOlympianHero
    .abilities(&[
        whenever_attacks(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .first_time_each_turn()
            .effect(&Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
