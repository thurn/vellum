// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Skittermaw {2}{B}
//! Creature — Insect Horror, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsatiableSkittermaw
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::VOID)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
