// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulk, Brutal Brawler {2}{G}{G}
//! Legendary Creature — Gamma Berserker Hero, 4/4
//!
//! Hulk attacks each combat if able.
//! Whenever Hulk attacks, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkBrutalBrawler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        whenever_attacks(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
