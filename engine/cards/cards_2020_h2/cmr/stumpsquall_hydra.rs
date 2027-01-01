// Generated from the card store by `just card header`: notes go below the end marker.
//! Stumpsquall Hydra {X}{G}{G}{G}
//! Creature — Hydra, 1/1
//!
//! When this creature enters, distribute X +1/+1 counters among it and any number of commanders.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StumpsquallHydra
    .abilities(&[when_enters(&Effect::Counters(
        CounterEffect::DistributeCountersBy {
            objects: permanents(Filter::AnyOf(&[
                Filter::OneOf(&Objects::This),
                Filter::Commander,
            ])),
            kind: CounterKind::PlusOne,
            count: Amount::X,
            some: false,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HYDRA: &str = Card::StumpsquallHydra;
    const COMMANDER: &str = Card::IsamaruHoundOfKonda;

    /// X is 2, and the Hydra dies with its enters trigger on the stack. The opponent casts their
    /// commander on the first turn.
    const fn hydra_gone(name: &'static str) -> Scenario {
        Scenario::new(name)
            .format(GameFormat::Commander)
            .interaction(&[Card::Murder])
            .command_zone(P0, &[COMMANDER])
            .command_zone(P1, &[COMMANDER])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[Card::Plains])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[HYDRA, Card::Murder])
            .library(P0, &[Card::Forest; 2])
    }

    const GONE: [Action; 10] = [
        THEM.casts(COMMANDER),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        ME.casts(HYDRA),
        ME.x(2),
        Resolve,
        ME.casts(Card::Murder),
        ME.targets(HYDRA),
        Resolve,
        Resolve,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        hydra_gone("with the Hydra gone, no commander need get its counters").actions(&[
            GONE[0],
            GONE[1],
            GONE[2],
            GONE[3],
            GONE[4],
            GONE[5],
            GONE[6],
            GONE[7],
            GONE[8],
            GONE[9],
            ME.no(),
            THEM.counters(COMMANDER, CounterKind::PlusOne, 0),
        ]),
        hydra_gone("with the Hydra gone, a commander may still get all its counters").actions(&[
            GONE[0],
            GONE[1],
            GONE[2],
            GONE[3],
            GONE[4],
            GONE[5],
            GONE[6],
            GONE[7],
            GONE[8],
            GONE[9],
            ME.yes(),
            THEM.counters(COMMANDER, CounterKind::PlusOne, 2),
        ]),
    ];
}
