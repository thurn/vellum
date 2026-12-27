// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherborn Marauder {3}{B}
//! Creature — Aetherborn Rogue, 2/2
//!
//! Flying, lifelink
//! When this creature enters, move any number of +1/+1 counters from other permanents you control
//! onto this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherbornMarauder
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[when_enters(&move_counters_among(
        Objects::Other(&permanents(Filter::Whose(&Players::You))),
        this(),
        CounterKind::PlusOne,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MARAUDER: &str = Card::AetherbornMarauder;
    const BEAR: &str = Card::GrizzlyBears;
    const ELF: &str = Card::LlanowarElves;
    const SHOCK: &str = Card::Shock;
    const SWAMP: &str = Card::Swamp;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aetherborn Marauder moves counters from two other permanents")
            .interaction(&[ELF])
            .hand(P0, &[MARAUDER])
            .permanents(
                P0,
                &[
                    Permanent::new(BEAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(ELF).counters(CounterKind::PlusOne, 1),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                ],
            )
            .actions(&[
                ME.casts(MARAUDER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEAR),
                ME.picks_up_to(ELF),
                ME.done_picking(),
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                ME.counters(ELF, CounterKind::PlusOne, 0),
                ME.counters(MARAUDER, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Aetherborn Marauder may move zero counters")
            .hand(P0, &[MARAUDER])
            .permanents(
                P0,
                &[
                    Permanent::new(BEAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                ],
            )
            .actions(&[
                ME.casts(MARAUDER),
                Resolve,
                Resolve,
                ME.done_picking(),
                ME.counters(BEAR, CounterKind::PlusOne, 2),
                ME.counters(MARAUDER, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("removing counters kills a creature with marked damage")
            .interaction(&[SHOCK])
            .hand(P0, &[SHOCK, MARAUDER])
            .permanents(
                P0,
                &[
                    Permanent::new(BEAR).counters(CounterKind::PlusOne, 1),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                ],
            )
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(BEAR),
                Resolve,
                ME.casts(MARAUDER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEAR),
                ME.has(Zone::Graveyard, BEAR, 1),
                ME.counters(MARAUDER, CounterKind::PlusOne, 1),
            ]),
    ];
}
