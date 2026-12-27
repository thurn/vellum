// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethergeode Miner {1}{W}
//! Creature — Dwarf Scout, 3/1
//!
//! Whenever this creature attacks, you get {E}{E} (two energy counters).
//! Pay {E}{E}: Exile this creature, then return it to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethergeodeMiner
    .abilities(&[
        whenever_attacks(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            2,
        )]))
        .effect(&sequence(&[
            exile(this()),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MINER: &str = Card::AethergeodeMiner;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("The blinked Miner is a new object")
        .player_counters(
            P0,
            &[Counters {
                kind: CounterKind::Energy,
                count: 2,
            }],
        )
        .permanents(
            P0,
            &[Permanent::new(MINER).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            ME.activates(MINER, 1),
            Resolve,
            ME.controls(MINER, 1),
            ME.counters(MINER, CounterKind::PlusOne, 0),
        ])];
}
