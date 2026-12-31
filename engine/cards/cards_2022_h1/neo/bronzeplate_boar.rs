// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronzeplate Boar {2}{R}
//! Artifact Creature — Equipment Boar, 3/2
//!
//! Trample
//! Equipped creature gets +3/+2 and has trample.
//! Reconfigure {5} ({5}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (unread b740c88a299d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeplateBoar
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::reconfigure_attach(mana("{5}")),
        Ability::reconfigure_unattach(mana("{5}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("testsigardasaid")
            .titled("Sigarda's Aid attaches a reconfigure creature as it enters")
            .interaction(&["Sigarda's Aid"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Silvercoat Lion",
                    "Sigarda's Aid",
                ],
            )
            .hand(P0, &["Bronzeplate Boar"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Bronzeplate Boar"),
                Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Bronzeplate Boar",
                    creature: false,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Bronzeplate Boar",
                    subtype: vellum_card::Subtype::Equipment,
                    has: true,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Bronzeplate Boar"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(8),
                        types: vellum_card::Types(1),
                        subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2048),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Silvercoat Lion"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Silvercoat Lion",
                    token: false,
                    power: 5,
                    toughness: 4,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Silvercoat Lion"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 67108864, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2048),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 4)),
                    },
                }),
            ]),
        Scenario::new("testpuresteelpaladin")
            .titled("Puresteel Paladin lets a reconfigure Equipment be attached for no mana")
            .interaction(&["Darksteel Relic", "Puresteel Paladin"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Silvercoat Lion",
                    "Bronzeplate Boar",
                    "Puresteel Paladin",
                    "Darksteel Relic",
                    "Darksteel Relic",
                ],
            )
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate_granted(P0, "Bronzeplate Boar", 0),
                Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Bronzeplate Boar",
                    creature: false,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Bronzeplate Boar",
                    subtype: vellum_card::Subtype::Equipment,
                    has: true,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Bronzeplate Boar"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(8),
                        types: vellum_card::Types(1),
                        subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2048),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Silvercoat Lion"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Silvercoat Lion",
                    token: false,
                    power: 5,
                    toughness: 4,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Silvercoat Lion"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 67108864, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2048),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 4)),
                    },
                }),
            ]),
    ];
}
