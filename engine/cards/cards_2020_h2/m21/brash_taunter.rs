// Generated from the card store by `just card header`: notes go below the end marker.
//! Brash Taunter {4}{R}
//! Creature — Goblin, 1/1
//!
//! Indestructible
//! Whenever this creature is dealt damage, it deals that much damage to target opponent.
//! {2}{R}, {T}: This creature fights another target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrashTaunter
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Carried,
            }),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&fight(this(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Brash Taunter fighting Serra Angel deals the damage it takes to the opponent",
    )
    .interaction(&[Card::SerraAngel])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::BrashTaunter,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::SerraAngel])
    .library(P1, &[Card::Island; 20])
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
        Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::activate(P0, Card::BrashTaunter, 1),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Life {
            player: P1,
            life: 16,
        }),
    ])];
}
