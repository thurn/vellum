// Generated from the card store by `just card header`: notes go below the end marker.
//! Melkotian Adjudicator {2}{U}
//! Creature — Melkotian Advisor, 2/1
//!
//! Flying, vigilance
//! Whenever you face a dilemma, put a +1/+1 counter on this creature. (You face a dilemma as you
//! choose one or more modes for a spell or ability.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MelkotianAdjudicator
        .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
        .abilities(&[
            Ability::triggered(&const { Trigger::faces_dilemma(Players::You) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Adjudicator grows when its controller faces a dilemma")
                .interaction(&[Card::Slagstorm])
                .battlefield(
                    P0,
                    &[
                        Card::MelkotianAdjudicator,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Slagstorm])
                .actions(&[
                    ME.casts(Card::Slagstorm),
                    // The second mode printed: damage to each player.
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Resolve,
                    ME.counters(Card::MelkotianAdjudicator, CounterKind::PlusOne, 1),
                ]),
        ];
}
