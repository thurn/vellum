// Generated from the card store by `just card header`: notes go below the end marker.
//! Share the Spoils {1}{R}
//! Enchantment
//!
//! When this enchantment enters and whenever an opponent loses the game, exile the top card of each
//! player's library.
//! During each player's turn, that player may play a land or cast a spell from among cards exiled
//! with this enchantment, and they may spend mana as though it were mana of any color to cast that
//! spell. When they do, exile the top card of their library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_LOSES: Trigger = Trigger::player_loses(Players::EachOpponent);

pub static CARD: CardDef = Printed::ShareTheSpoils
    .abilities(&[
        Ability::triggered(&const { Trigger::ENTERS.also(&OPPONENT_LOSES) })
            .effect(&exile_linked(top_of_library(&each_player(), 1))),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::LinkedPlayOnOwnTurn,
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::plays_this_way(Players::EachPlayer, Filter::Any))
            .effect(&exile_linked(top_of_library(&that_player(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Share the Spoils lets nobody play its exiled card outside their own turn")
            .interaction(&[
                Card::ExoticOrchard,
                Card::LightningBolt,
                Card::ReliquaryTower,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::ShareTheSpoils])
            .library(
                P0,
                &[
                    Card::ExoticOrchard,
                    Card::LightningBolt,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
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
            .command_zone(P0, &[Card::IsamaruHoundOfKonda])
            .life(P1, 20)
            .library(P1, &[Card::Island; 20])
            .command_zone(P1, &[Card::IsamaruHoundOfKonda])
            .life(P2, 20)
            .library(P2, &[Card::Island; 20])
            .command_zone(P2, &[Card::IsamaruHoundOfKonda])
            .life(P3, 20)
            .library(
                P3,
                &[
                    Card::ReliquaryTower,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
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
            .command_zone(P3, &[Card::IsamaruHoundOfKonda])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ShareTheSpoils),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::LightningBolt),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::ReliquaryTower),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P3,
                    zone: Zone::Exile,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P2,
                    zone: Zone::Exile,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 0,
                }),
            ]),
        Scenario::new(
            "Share the Spoils offers the other halves of modal, split and adventurer cards",
        )
        .interaction(&[
            Card::AlrundGodOfTheCosmos,
            Card::ArdenvaleTactician,
            Card::EsikaGodOfTheTree,
            Card::FireIce,
            Card::LovestruckBeast,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Untap)
        .seats(4)
        .format(GameFormat::Commander)
        .life(P0, 20)
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::ShareTheSpoils])
        .library(
            P0,
            &[
                Card::Mountain,
                Card::LovestruckBeast,
                Card::ArdenvaleTactician,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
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
        .command_zone(P0, &[Card::IsamaruHoundOfKonda])
        .life(P1, 20)
        .library(
            P1,
            &[
                Card::FireIce,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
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
        .command_zone(P1, &[Card::IsamaruHoundOfKonda])
        .life(P2, 20)
        .library(
            P2,
            &[
                Card::EsikaGodOfTheTree,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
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
        .command_zone(P2, &[Card::IsamaruHoundOfKonda])
        .life(P3, 20)
        .library(
            P3,
            &[
                Card::AlrundGodOfTheCosmos,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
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
        .command_zone(P3, &[Card::IsamaruHoundOfKonda])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, Card::ShareTheSpoils),
            Action::Cast {
                player: P0,
                card: Card::LovestruckBeast,
                face: FaceIx::BACK,
                costs: Castings::NONE,
            },
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P2),
            Action::pass(P2),
            Action::pass(P3),
            Action::pass(P3),
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, Card::ArdenvaleTactician),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P2),
            Action::pass(P2),
            Action::pass(P3),
            Action::pass(P3),
            Action::pass(P0),
            Action::pass(P0),
            Action::Cast {
                player: P0,
                card: Card::FireIce,
                face: FaceIx::BACK,
                costs: Castings::NONE,
            },
            Action::choose(P0, DecisionKind::Target, Card::Mountain),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P2),
            Action::pass(P2),
            Action::pass(P3),
            Action::pass(P3),
            Action::cast(P0, Card::AlrundGodOfTheCosmos),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Land" }),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P2),
            Action::pass(P2),
            Action::pass(P3),
            Action::pass(P3),
            Action::Cast {
                player: P0,
                card: Card::EsikaGodOfTheTree,
                face: FaceIx::BACK,
                costs: Castings::NONE,
            },
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 17,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::ArdenvaleTactician,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::LovestruckBeast),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: None,
                count: 5,
            }),
            Action::assert(Assertion::Count {
                player: P3,
                zone: Zone::Exile,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P2,
                zone: Zone::Exile,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: None,
                count: 1,
            }),
        ]),
    ];
}
