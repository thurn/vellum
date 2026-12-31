// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Scrivener {4}{B}
//! Creature — Vampire Warlock, 2/2
//!
//! Flying
//! Whenever you gain life during your turn, put a +1/+1 counter on this creature.
//! Whenever you lose life during your turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTER: Effect = add_counters(this(), CounterKind::PlusOne, 1);

pub static CARD: CardDef = Printed::VampireScrivener
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::gains_life(Players::You))
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&COUNTER),
        Ability::triggered(&Trigger::loses_life(Players::You))
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&COUNTER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Vampire Scrivener ignores Rakdos Charm's damage on another player's turn",
    )
    .interaction(&[Card::Badlands, Card::KoboldsOfKherKeep, Card::RakdosCharm])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(
        P0,
        &[
            Card::VampireScrivener,
            Card::KoboldsOfKherKeep,
            Card::KoboldsOfKherKeep,
            Card::KoboldsOfKherKeep,
            Card::Badlands,
            Card::Badlands,
        ],
    )
    .hand(P0, &[Card::RakdosCharm])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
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
        Action::cast(P0, Card::RakdosCharm),
        Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 2 }),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 16,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::VampireScrivener,
            kind: CounterKind::PlusOne,
            count: 0,
        }),
    ])];
}
