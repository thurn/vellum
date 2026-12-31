// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Geists {2}{U}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's untap step for as long as you control this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungeonGeists
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(target()),
                    when: When::Never,
                },
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dungeon Geists' creature may untap once Act of Treason takes the Geists")
            .interaction(&[Card::ActOfTreason])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::DungeonGeists])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::CrawWurm,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P1, &[Card::ActOfTreason])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::DungeonGeists),
                Action::cast(P1, Card::ActOfTreason),
                Action::choose(P1, DecisionKind::Target, Card::DungeonGeists),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 4,
                    step: TurnStep::Draw,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::DungeonGeists,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::CrawWurm,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::DungeonGeists,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::CrawWurm,
                    count: 0,
                }),
            ]),
        Scenario::new(
            "Dungeon Geists' creature stays locked after Mind Control gives it to another player",
        )
        .interaction(&[Card::MindControl])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[Card::DungeonGeists, Card::MindControl])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::CrawWurm])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, Card::DungeonGeists),
            Action::pass(P0),
            Action::cast(P0, Card::MindControl),
            Action::choose(P0, DecisionKind::Target, Card::CrawWurm),
            Action::pass(P1),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::Draw,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::DungeonGeists,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::CrawWurm,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: Card::DungeonGeists,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: Card::CrawWurm,
                count: 1,
            }),
        ]),
        Scenario::new("Dungeon Geists that are blinked stop holding the first creature tapped")
            .interaction(&[Card::Cloudshift])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::DungeonGeists, Card::Cloudshift])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::CrawWurm, Card::EliteVanguard])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::DungeonGeists),
                Action::choose(P0, DecisionKind::Target, Card::CrawWurm),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Cloudshift),
                Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Draw,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::DungeonGeists,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::CrawWurm,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::EliteVanguard,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::DungeonGeists,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::EliteVanguard,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::CrawWurm,
                    count: 0,
                }),
            ]),
    ];
}
