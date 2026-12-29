// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Nomad Student {3}{W}
//! Creature — Human Monk, 2/2
//!
//! Flying
//! At the beginning of your end step, if this creature didn't attack this turn, put a +1/+1 counter
//! on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirNomadStudent
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, you()))
        .only_if(&Condition::Not(&Condition::Is(
            this(),
            Filter::AttackedThisTurn,
        )))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
