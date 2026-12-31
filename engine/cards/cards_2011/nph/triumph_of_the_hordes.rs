// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumph of the Hordes {2}{G}{G}
//! Sorcery
//!
//! Until end of turn, creatures you control get +1/+1 and gain trample and infect. (Creatures with
//! infect deal damage to creatures in the form of -1/-1 counters and to players in the form of
//! poison counters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphOfTheHordes
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::INFECT)),
        ],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Triumph of the Hordes leaves Chromatic Lantern unchanged")
                .interaction(&[Card::ChromaticLantern])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::ChromaticLantern,
                        Card::GrizzlyBears,
                    ],
                )
                .hand(P0, &[Card::TriumphOfTheHordes])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::TriumphOfTheHordes),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Chromatic Lantern"),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(0),
                            types: vellum_card::Types(1),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(0),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: None,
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
                            keywords: vellum_card::Keywords(17_592_186_046_464),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((3, 3)),
                        },
                    }),
                ]),
        ];
}
