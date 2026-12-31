// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Revenge {5}{G}{G}
//! Creature — Elemental, 8/5
//!
//! This spell can't be countered.
//! Haste
//! This creature can't be the target of nongreen spells or abilities from nongreen sources.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasRevenge
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetedBySource(
                Objects::This,
                Filter::Not(&Filter::Colors(Colors::GREEN)),
            ),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A green spell can target Gaea's Revenge")
            .interaction(&[Card::TitanicGrowth])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::GaeasRevenge, Card::Forest, Card::Forest])
            .hand(P0, &[Card::TitanicGrowth])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::TitanicGrowth),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::GaeasRevenge,
                    token: false,
                    power: 12,
                    toughness: 9,
                }),
            ]),
        Scenario::new("A green ability can target Gaea's Revenge")
            .interaction(&[Card::SomberwaldAlpha])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::GaeasRevenge,
                    Card::SomberwaldAlpha,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::activate(P1, Card::SomberwaldAlpha, 1),
                Action::choose(P1, DecisionKind::Target, Card::GaeasRevenge),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P1,
                        name: Some(Card::GaeasRevenge),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 64, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2052),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((8, 5)),
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::GaeasRevenge,
                    token: false,
                    power: 8,
                    toughness: 5,
                }),
            ]),
    ];
}
