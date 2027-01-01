// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma's Will {3}{W}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Creatures you control gain flying, vigilance, and double strike until end of turn.
//! • Creatures you control gain lifelink, indestructible, and protection from each color until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_YOU_CONTROL: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::AkromasWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &modify(
                    CREATURES_YOU_CONTROL,
                    &[Modification::AddKeywords(
                        Keywords::FLYING
                            .union(Keywords::VIGILANCE)
                            .union(Keywords::DOUBLE_STRIKE),
                    )],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    CREATURES_YOU_CONTROL,
                    &[
                        Modification::AddKeywords(
                            Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
                        ),
                        Modification::AddProtection(Protection::Colors(Colors::ALL)),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Akroma's Will gives one mode's abilities without a commander")
                .interaction(&[Card::KitesailCorsair, Card::ObNixilisOfTheBlackOath])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .format(GameFormat::Commander)
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::KitesailCorsair,
                    ],
                )
                .hand(P0, &[Card::AkromasWill])
                .library(P0, &[Card::Island; 20])
                .command_zone(P0, &[Card::ObNixilisOfTheBlackOath])
                .library(P1, &[Card::Island; 20])
                .command_zone(P1, &[Card::ObNixilisOfTheBlackOath])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::KitesailCorsair),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(2),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([
                                0,
                                0,
                                0,
                                0,
                                288_230_376_151_711_744,
                                0,
                                134_217_728,
                                0,
                                0,
                            ]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(0),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((2, 1)),
                        },
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::KitesailCorsair),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(2),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([
                                0,
                                0,
                                0,
                                0,
                                288_230_376_151_711_744,
                                0,
                                134_217_728,
                                0,
                                0,
                            ]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(0),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((2, 1)),
                        },
                    }),
                    Action::cast(P0, Card::AkromasWill),
                    Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::KitesailCorsair),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(2),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([
                                0,
                                0,
                                0,
                                0,
                                288_230_376_151_711_744,
                                0,
                                134_217_728,
                                0,
                                0,
                            ]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(34048),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((2, 1)),
                        },
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::KitesailCorsair),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(2),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([
                                0,
                                0,
                                0,
                                0,
                                288_230_376_151_711_744,
                                0,
                                134_217_728,
                                0,
                                0,
                            ]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(34048),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((2, 1)),
                        },
                    }),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                ]),
        ];
}
