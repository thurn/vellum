// Generated from the card store by `just card header`: notes go below the end marker.
//! Lae'zel, Vlaakith's Champion {2}{W}
//! Legendary Creature — Gith Warrior, 3/3
//!
//! If you would put one or more counters on a creature or planeswalker you control or on yourself,
//! put that many plus one of each of those kinds of counters on that permanent or player instead.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_MORE: Replacement = Replacement::counters_you_put(
    &Filter::All(&[
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        yours(),
    ]),
    Players::You,
    Rewrite::Plus(1),
);

pub static CARD: CardDef = Printed::LaezelVlaakithsChampion
    .abilities(&[
        Ability::replacing(&ONE_MORE),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Lae'zel adds a counter to the ones Dragonscale Boon puts on its controller's creature",
        )
        .interaction(&[Card::DragonscaleBoon])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::LaezelVlaakithsChampion,
                Card::GrizzlyBears,
            ],
        )
        .hand(P0, &[Card::DragonscaleBoon])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, Card::DragonscaleBoon),
            Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::GrizzlyBears,
                kind: CounterKind::PlusOne,
                count: 3,
            }),
        ]),
        Scenario::new("Lae'zel adds no counter to a poison counter an opponent gets")
            .interaction(&[Card::IchorRats])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::LaezelVlaakithsChampion,
                ],
            )
            .hand(P0, &[Card::IchorRats])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::IchorRats),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::PlayerCounters {
                    player: P0,
                    kind: CounterKind::Poison,
                    count: 2,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P1,
                    kind: CounterKind::Poison,
                    count: 1,
                }),
            ]),
        Scenario::new("Lae'zel adds a loyalty counter to a planeswalker as it enters")
            .interaction(&[Card::ChandraFireArtisan])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::LaezelVlaakithsChampion,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::ChandraFireArtisan])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ChandraFireArtisan),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::ChandraFireArtisan,
                    kind: CounterKind::Loyalty,
                    count: 5,
                }),
            ]),
    ];
}
