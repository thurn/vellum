// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn of the Black Rose {3}{B}
//! Creature — Human Assassin, 1/3
//!
//! Deathtouch
//! When this creature enters, you become the monarch.
// End of the generated card header.
// Provisional (unread c67bbee03f7e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornOfTheBlackRose
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&become_monarch(you()))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Okoye gains double strike and trample attacking the monarch")
                .interaction(&["Okoye, Mighty and Adored"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &["Forest", "Forest", "Plains", "Plains", "Grizzly Bears"],
                )
                .hand(P0, &["Okoye, Mighty and Adored"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Swamp", "Swamp", "Swamp", "Swamp"])
                .hand(P1, &["Thorn of the Black Rose"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, "Okoye, Mighty and Adored"),
                    Action::cast(P1, "Thorn of the Black Rose"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                    Action::choose(P0, DecisionKind::Attacker, "Grizzly Bears"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Grizzly Bears",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Grizzly Bears"),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 2, 0, 0, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(34816),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((3, 3)),
                        },
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Grizzly Bears"),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 2, 0, 0, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(34816),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((3, 3)),
                        },
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 14,
                    }),
                ]),
        ];
}
