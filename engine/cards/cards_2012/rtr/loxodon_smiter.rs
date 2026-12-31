// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Smiter {1}{G}{W}
//! Creature — Elephant Soldier, 4/4
//!
//! This spell can't be countered.
//! If a spell or ability an opponent controls causes you to discard this card, put it onto the
//! battlefield instead of putting it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonSmiter
    .abilities(&[
        Ability::rule_change(&vellum_card::CANT_BE_COUNTERED),
        Ability::discarded_onto_battlefield(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Loxodon Smiter discarded to an opponent's Thoughtseize enters the battlefield",
        )
        .interaction(&[Card::Thoughtseize])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Swamp])
        .hand(P0, &[Card::Thoughtseize])
        .library(P0, &[Card::Island; 20])
        .hand(P1, &[Card::LoxodonSmiter])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::Thoughtseize),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 18,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::Thoughtseize),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::LoxodonSmiter),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::LoxodonSmiter,
                count: 1,
            }),
        ]),
        Scenario::new("Loxodon Smiter discarded to its owner's Sift goes to the graveyard")
            .interaction(&[Card::Sift])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::LoxodonSmiter, Card::Sift])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Sift),
                Action::choose(P0, DecisionKind::ChooseObject, Card::LoxodonSmiter),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Sift),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::LoxodonSmiter),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::LoxodonSmiter,
                    count: 0,
                }),
            ]),
    ];
}
