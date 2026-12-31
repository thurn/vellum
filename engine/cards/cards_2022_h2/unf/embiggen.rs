// Generated from the card store by `just card header`: notes go below the end marker.
//! Embiggen {G}
//! Instant
//!
//! Until end of turn, target non-Brushwagg creature gets +1/+1 for each supertype, card type, and
//! subtype it has.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_BRUSHWAGG: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::Subtype(Subtype::Brushwagg)),
]);

const WORDS: Amount = Amount::TypeWordCount(target());

pub static CARD: CardDef = Printed::Embiggen
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(NON_BRUSHWAGG))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&WORDS, &WORDS)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Embiggen ignores the types Relic's Roar adds after it resolves")
                .interaction(&[Card::BlightedAgent, Card::RelicsRoar, Card::TropicalIsland])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::TropicalIsland,
                        Card::TropicalIsland,
                        Card::BlightedAgent,
                    ],
                )
                .hand(P0, &[Card::RelicsRoar, Card::Embiggen])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::Embiggen),
                    Action::pass(P0),
                    Action::cast(P0, Card::RelicsRoar),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::BlightedAgent,
                        token: false,
                        power: 8,
                        toughness: 7,
                    }),
                ]),
        ];
}
