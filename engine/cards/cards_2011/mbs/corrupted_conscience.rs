// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Conscience {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! Enchanted creature has infect. (It deals damage to creatures in the form of -1/-1 counters and
//! to players in the form of poison counters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptedConscience
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INFECT)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Control of an infected creature changes and its infect stays")
                .interaction(&["Enslave", "Phyrexian Obliterator"])
                .seed(0)
                .battlefield(
                    P0,
                    &[
                        "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp",
                        "Swamp", "Island", "Island",
                    ],
                )
                .hand(P0, &["Corrupted Conscience", "Enslave"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Phyrexian Obliterator"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Corrupted Conscience"),
                    Action::cast(P0, "Enslave"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Phyrexian Obliterator",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Corrupted Conscience",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Enslave",
                        count: 1,
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Phyrexian Obliterator"),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(4),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([
                                0,
                                0,
                                0,
                                0,
                                72_057_594_037_927_936,
                                0,
                                16_777_216,
                                0,
                                0,
                            ]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(17_592_186_046_464),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((5, 5)),
                        },
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::PlayerCounters {
                        player: P1,
                        kind: CounterKind::Poison,
                        count: 1,
                    }),
                ]),
        ];
}
