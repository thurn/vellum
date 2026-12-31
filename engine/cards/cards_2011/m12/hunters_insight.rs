// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Insight {2}{G}
//! Instant
//!
//! Choose target creature you control. Whenever that creature deals combat damage to a player or
//! planeswalker this turn, draw that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::HuntersInsight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&delay_with(1, target())),
        // "That creature" is the one the spell targeted.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::PlayerOrPlaneswalker,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Combat damage draws that many cards")
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::GoblinPiker],
            )
            .hand(P0, &[Card::HuntersInsight])
            .library(P0, &[Card::Island; 5])
            .actions(&[
                ME.casts(Card::HuntersInsight),
                Resolve,
                ME.passes(),
                ME.attacks_with(Card::GoblinPiker),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(18),
                ME.has_cards(Zone::Hand, 2),
            ]),
        Scenario::new("Hunter's Insight draws cards equal to Stampeding Rhino's combat damage")
            .interaction(&[Card::StampedingRhino])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Forest", "Forest", "Forest", "Stampeding Rhino"])
            .hand(P0, &["Hunter's Insight"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, "Stampeding Rhino"),
                Action::pass(P0),
                Action::cast(P0, "Hunter's Insight"),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 5,
                }),
            ]),
    ];
}
