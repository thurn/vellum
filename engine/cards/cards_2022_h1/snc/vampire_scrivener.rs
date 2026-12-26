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
