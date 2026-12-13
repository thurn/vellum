// Generated from the card store by `just card header`: notes go below the end marker.
//! Armasaur Guide {4}{W}
//! Creature — Dinosaur, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Whenever you attack with three or more creatures, put a +1/+1 counter on target creature you
//! control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmasaurGuide
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::at_least(3),
    ))
    .target(&TargetSpec::permanent(creature_you_control()))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
