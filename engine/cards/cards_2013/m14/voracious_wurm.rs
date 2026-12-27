// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Wurm {1}{G}
//! Creature — Wurm, 2/2
//!
//! This creature enters with X +1/+1 counters on it, where X is the amount of life you've gained
//! this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousWurm
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WURM: &str = Card::VoraciousWurm;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("it enters with a counter for each life gained this turn")
            .hand(P0, &[Card::AngelsMercy, WURM])
            .interaction(&[Card::AngelsMercy])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::AngelsMercy),
                Resolve,
                ME.casts(WURM),
                Resolve,
                ME.counters(WURM, CounterKind::PlusOne, 7),
                ME.pt(WURM, 9, 9),
            ]),
        Scenario::new("it enters with no counters when no life was gained")
            .hand(P0, &[WURM])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(WURM),
                Resolve,
                ME.counters(WURM, CounterKind::PlusOne, 0),
                ME.pt(WURM, 2, 2),
            ]),
    ];
}
