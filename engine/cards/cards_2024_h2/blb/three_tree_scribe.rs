// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Tree Scribe {1}{G}
//! Creature — Frog Druid, 2/3
//!
//! Whenever this creature or another creature you control leaves the battlefield without dying, put
//! a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ThreeTreeScribe
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::LeavesWithoutDying,
        Subject::ThisOr(creature_you_control()),
    ))
    .target(&TargetSpec::permanent(creature_you_control()))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
