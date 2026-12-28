// Generated from the card store by `just card header`: notes go below the end marker.
//! Jett Reno, Problem Solver {1}{U}
//! Legendary Creature — Human Artificer, 1/2
//!
//! Whenever Jett Reno becomes tapped, surveil 1. If her power is 4 or greater, instead draw a card.
//! Whenever you face a dilemma, put a +1/+1 counter on Jett Reno. (You face a dilemma as you choose
//! one or more modes for a spell or ability.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::JettRenoProblemSolver
        .abilities(&[
            Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&if_else(
                Condition::Compare(
                    Amount::Power(Objects::This),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &draw(you(), 1),
                &surveil(you(), 1),
            )),
            Ability::triggered(&const { Trigger::faces_dilemma(Players::You) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Jett Reno grows when her controller faces a dilemma")
                .interaction(&[Card::Slagstorm])
                .battlefield(
                    P0,
                    &[
                        Card::JettRenoProblemSolver,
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
                    ME.counters(Card::JettRenoProblemSolver, CounterKind::PlusOne, 1),
                ]),
        ];
}
