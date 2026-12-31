// Generated from the card store by `just card header`: notes go below the end marker.
//! O-Naginata {1}
//! Artifact — Equipment
//!
//! This Equipment can be attached only to a creature with power 3 or greater.
//! Equipped creature gets +3/+0 and has trample.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ONaginata
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: you(),
            what: Governed::OfPermanents {
                permanents: this(),
                rule: PermanentRule::AttachedOnlyTo(&Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_least(3),
                ])),
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("testequipillegaltargetdoesnotmoveequipment")
            .titled(
                "O-Naginata stays where it is when equipped to a creature with too little power",
            )
            .interaction(&["Benevolent Bodyguard"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "O-Naginata",
                    "Barbarian Horde",
                    "Benevolent Bodyguard",
                    "Wastes",
                    "Wastes",
                    "Wastes",
                    "Wastes",
                ],
            )
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::ActivationAvailable {
                    player: P0,
                    card: "O-Naginata",
                    available: true,
                }),
                Action::activate(P0, "O-Naginata", 2),
                Action::choose(P0, DecisionKind::Target, "Barbarian Horde"),
                Action::pass(P0),
                Action::activate(P0, "O-Naginata", 2),
                Action::choose(P0, DecisionKind::Target, "Benevolent Bodyguard"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Barbarian Horde",
                    token: false,
                    power: 6,
                    toughness: 3,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Benevolent Bodyguard",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("O-Naginata"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(1),
                        subtypes: vellum_card::Subtypes([33_554_432, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Barbarian Horde"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("O-Naginata"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(1),
                        subtypes: vellum_card::Subtypes([33_554_432, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Barbarian Horde"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
            ])];
}
