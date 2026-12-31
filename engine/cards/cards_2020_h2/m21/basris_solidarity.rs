// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri's Solidarity {1}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasrisSolidarity
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Basri's Solidarity puts counters only on your creatures")
                .interaction(&[Card::RagingGoblin, Card::ScrybSprites])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::SavannahLions,
                        Card::ScrybSprites,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::BasrisSolidarity])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::RagingGoblin])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::BasrisSolidarity),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::SavannahLions,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::ScrybSprites,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P1,
                        card: Card::RagingGoblin,
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                ]),
        ];
}
