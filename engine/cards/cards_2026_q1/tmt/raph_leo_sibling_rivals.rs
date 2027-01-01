// Generated from the card store by `just card header`: notes go below the end marker.
//! Raph & Leo, Sibling Rivals {1}{R/W}{R/W}
//! Legendary Creature — Mutant Ninja Turtle, 2/4
//!
//! Whenever Raph & Leo attack, if it's the first combat phase of the turn, untap one or two target
//! attacking creatures. After this phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaphLeoSiblingRivals
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::Untap(target()),
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Combat,
            phases: &[TurnPhase::Combat],
            only: None,
        }),
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[creature(), Filter::Attacking])).range(1, 2))
    .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))])
    .card();
