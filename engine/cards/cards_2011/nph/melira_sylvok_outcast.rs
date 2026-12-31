// Generated from the card store by `just card header`: notes go below the end marker.
//! Melira, Sylvok Outcast {1}{G}
//! Legendary Creature — Human Scout, 2/2
//!
//! You can't get poison counters.
//! Creatures you control can't have -1/-1 counters put on them.
//! Creatures your opponents control lose infect.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeliraSylvokOutcast
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GetCounters(CounterKind::Poison),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                rule: PermanentRule::CantGetCounters(CounterKind::MinusOne),
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[Modification::LoseKeywords(Keywords::INFECT)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature that loses infect deals ordinary damage")
                .interaction(&["Tine Shrike"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Melira, Sylvok Outcast"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Tine Shrike"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Attacker, "Tine Shrike"),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::PlayerCounters {
                        player: P0,
                        kind: CounterKind::Poison,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 18,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
        ];
}
