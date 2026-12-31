// Generated from the card store by `just card header`: notes go below the end marker.
//! Shanid, Sleepers' Scourge {1}{R}{W}{B}
//! Legendary Creature — Human Knight, 2/4
//!
//! Menace
//! Other legendary creatures you control have menace.
//! Whenever you play a legendary land or cast a legendary spell, you draw a card and you lose 1
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShanidSleepersScourge
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::PlaysFrom {
                        from: ZoneSet::ALL,
                        kind: vellum_card::PlayKind::LandOrSpell,
                    },
                    vellum_card::Subject::A(Filter::Supertypes(Supertypes::LEGENDARY)),
                )
                .whose(Players::You)
            },
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHANID: &str = Card::ShanidSleepersScourge;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("playing a legendary land draws a card and loses 1 life")
            .interaction(&[Card::Karakas])
            .battlefield(P0, &[SHANID])
            .hand(P0, &[Card::Karakas])
            .actions(&[ME.plays(Card::Karakas), stack(1), Resolve, ME.life(19)]),
        Scenario::new("playing a nonlegendary land does not trigger")
            .battlefield(P0, &[SHANID])
            .hand(P0, &[Card::Forest])
            .actions(&[ME.plays(Card::Forest), stack(0), ME.life(20)]),
        Scenario::new(
            "Shanid draws for both the legendary Academy Ruins and the legendary Mox Amber",
        )
        .interaction(&[Card::AcademyRuins, Card::MoxAmber])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::ShanidSleepersScourge])
        .hand(P0, &[Card::AcademyRuins, Card::MoxAmber])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::PlayLand {
                player: P0,
                card: Card::AcademyRuins,
            },
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::cast(P0, Card::MoxAmber),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 18,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 2,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
        ]),
        Scenario::new("Shanid gives your other legendary creature menace and not an opponent's")
            .interaction(&[Card::GaddockTeeg, Card::Memnite])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::ShanidSleepersScourge,
                    Card::Memnite,
                    Card::GaddockTeeg,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::GaddockTeeg])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::GaddockTeeg),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(17),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            34_359_738_368,
                            0,
                            0,
                            8192,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(4_194_304),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((2, 2)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::Memnite),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 34_359_738_368, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((1, 1)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P1,
                        name: Some(Card::GaddockTeeg),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(17),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            34_359_738_368,
                            0,
                            0,
                            8192,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((2, 2)),
                    },
                }),
            ]),
    ];
}
