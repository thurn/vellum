// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis Angel {4}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, another target permanent gains indestructible for as long as you
//! control this creature. (Effects that say "destroy" don't destroy it. A creature with
//! indestructible can't be destroyed by damage.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Aegis Angel destroyed after entering leaves its target indestructible no longer",
        )
        .interaction(&[Card::Murder, Card::Scrubland])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::Scrubland,
                Card::SilvercoatLion,
            ],
        )
        .hand(P0, &[Card::AegisAngel, Card::Murder])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::AegisAngel),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, Card::Murder),
            Action::choose(P0, DecisionKind::Target, Card::AegisAngel),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::AegisAngel),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::Murder),
                count: 1,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(Card::SilvercoatLion),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(1),
                    types: vellum_card::Types(4),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 67_108_864, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(0),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((2, 2)),
                },
            }),
        ]),
        Scenario::new("Aegis Angel's indestructibility ends when Act of Treason takes the Angel")
            .interaction(&[Card::ActOfTreason])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::SilvercoatLion,
                ],
            )
            .hand(P0, &[Card::AegisAngel])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P1, &[Card::ActOfTreason])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::AegisAngel),
                Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P1, Card::ActOfTreason),
                Action::choose(P1, DecisionKind::Target, Card::AegisAngel),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::ActOfTreason),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::AegisAngel,
                    count: 1,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::SilvercoatLion),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 67_108_864, 0, 0, 0, 0, 0]),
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
