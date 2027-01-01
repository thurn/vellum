// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Battle Squad {5}{R}
//! Creature — Goblin Samurai, 6/6
//!
//! Whenever one or more modified creatures you control attack, untap all modified creatures you
//! control. After this phase, there is an additional combat phase. This ability triggers only once
//! each turn. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MODIFIED: Filter = Filter::All(&[creature(), yours(), Filter::Modified]);

pub static CARD: CardDef = Printed::AkkiBattleSquad
    .abilities(&[Ability::triggered(
        &const { Trigger::attack_with(Players::You, MODIFIED, Declared::at_least(1)) },
    )
    .triggers_once_each_turn()
    .effect(&sequence(&[
        Effect::Untap(permanents(MODIFIED)),
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Combat,
            phases: &[TurnPhase::Combat],
            only: None,
        }),
    ]))])
    .card();
