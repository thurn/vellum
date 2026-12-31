// Generated from the card store by `just card header`: notes go below the end marker.
//! Curiosity {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Provisional (unread 21a5986188c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Curiosity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::deals_damage(Subject::AttachedTo, Dealing::Any, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Curiosity draws when Nettle Drone's noncombat damage reaches an opponent",
    )
    .interaction(&[Card::NettleDrone, Card::FelixFiveBoots])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &["Felix Five-Boots", "Nettle Drone", "Island"])
    .hand(P0, &["Curiosity"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Curiosity"),
        Action::choose(P0, DecisionKind::Target, "Nettle Drone"),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::activate(P0, "Nettle Drone", 0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Stack { count: 1 }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
    ])];
}
