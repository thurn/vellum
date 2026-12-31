// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquitect's Will {U}
//! Kindred Sorcery — Merfolk
//!
//! Put a flood counter on target land. That land is an Island in addition to its other types for as
//! long as it has a flood counter on it. If you control a Merfolk, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AquitectsWill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(land()))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Flood, 1),
            modify(
                target(),
                &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                    Subtype::Island,
                ))],
                Duration::WhileAffectedHas(CounterKind::Flood),
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Merfolk),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Vampire Hexmage removes the flood counter and the land stops being an Island",
        )
        .interaction(&[Card::VampireHexmage])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Island, Card::Mountain, Card::VampireHexmage])
        .hand(P0, &[Card::AquitectsWill])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::AquitectsWill),
            Action::choose(P0, DecisionKind::Target, Card::Mountain),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, Card::VampireHexmage, 0),
            Action::choose(P0, DecisionKind::Target, Card::Mountain),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::AquitectsWill),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::VampireHexmage),
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::Mountain,
                kind: CounterKind::Flood,
                count: 0,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: Card::Mountain,
                subtype: vellum_card::Subtype::Mountain,
                has: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: Card::Mountain,
                subtype: vellum_card::Subtype::Island,
                has: false,
            }),
        ]),
        Scenario::new("A land flooded by Aquitect's Will taps for blue to cast Ancestral Recall")
            .interaction(&[Card::AncestralRecall])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Mountain])
            .hand(P0, &[Card::AquitectsWill, Card::AncestralRecall])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::AquitectsWill),
                Action::choose(P0, DecisionKind::Target, Card::Mountain),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P0, Card::AncestralRecall),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::AquitectsWill),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::AncestralRecall),
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::Mountain,
                    kind: CounterKind::Flood,
                    count: 1,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::Mountain,
                    subtype: vellum_card::Subtype::Mountain,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::Mountain,
                    subtype: vellum_card::Subtype::Island,
                    has: true,
                }),
            ]),
    ];
}
