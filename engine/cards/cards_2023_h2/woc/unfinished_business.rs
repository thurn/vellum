// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfinished Business {3}{W}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield, then return up to two target
//! Aura and/or Equipment cards from your graveyard to the battlefield attached to that creature.
//! (If the Auras can't enchant that creature, they remain in your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnfinishedBusiness
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            ),
            TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Subtype(Subtype::Equipment),
                    ]),
                    yours(),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_battlefield(nth_target(0)),
            put_onto_attached(
                &onto_battlefield(nth_target(1)),
                &Filter::OneOf(&Objects::Those),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Unfinished Business puts Holy Strength on a returned Tergrid")
            .interaction(&[Card::HolyStrength, Card::TergridGodOfFright])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::UnfinishedBusiness])
            .graveyard(P0, &[Card::TergridGodOfFright, Card::HolyStrength])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::UnfinishedBusiness),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::HolyStrength),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::TergridGodOfFright),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::TergridGodOfFright,
                    token: false,
                    power: 5,
                    toughness: 7,
                }),
            ]),
        Scenario::new("Unfinished Business returns Glasswing Grace as an Aura")
            .interaction(&[Card::GlasswingGrace])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::UnfinishedBusiness])
            .graveyard(P0, &["Grizzly Bears", Card::GlasswingGrace])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::UnfinishedBusiness),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::GlasswingGrace),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(5),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Grizzly Bears"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Grizzly Bears",
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
    ];
}
