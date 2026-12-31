// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonfire Blade {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has hexproof from monocolored.
//! Equip {4}. This ability costs {1} less to activate for each color of the creature it targets.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonfireBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HEXPROOF_FROM_MONOCOLORED),
            ],
        }),
        Ability::equip(mana("{4}")).costs_less_by(&Amount::ColorsOf(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dragonfire Blade's equip costs {1} less for each color of its target")
                .interaction(&[
                    Card::AegisTurtle,
                    Card::GlintEyeNephilim,
                    Card::GrizzledLeotau,
                    Card::MantisRider,
                ])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[
                        Card::DragonfireBlade,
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
                        Card::Ornithopter,
                        Card::AegisTurtle,
                        Card::GrizzledLeotau,
                        Card::MantisRider,
                        Card::GlintEyeNephilim,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::DragonfireBlade, 1),
                    Action::choose(P0, DecisionKind::Target, Card::Ornithopter),
                    Action::activate(P0, Card::DragonfireBlade, 1),
                    Action::choose(P0, DecisionKind::Target, Card::AegisTurtle),
                    Action::activate(P0, Card::DragonfireBlade, 1),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzledLeotau),
                    Action::activate(P0, Card::DragonfireBlade, 1),
                    Action::choose(P0, DecisionKind::Target, Card::MantisRider),
                    Action::activate(P0, Card::DragonfireBlade, 1),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::DragonfireBlade),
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
                                name: Some(Card::GlintEyeNephilim),
                                index: 0,
                            }),
                            enchanted_player: None,
                            pt: None,
                        },
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::GlintEyeNephilim,
                        token: false,
                        power: 4,
                        toughness: 4,
                    }),
                ]),
        ];
}
