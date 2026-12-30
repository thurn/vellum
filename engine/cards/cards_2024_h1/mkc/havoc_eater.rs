// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Eater {5}{R}{R}
//! Creature — Elemental, 3/3
//!
//! Flying
//! When this creature enters, for each opponent, goad up to one target creature that opponent
//! controls. Put X +1/+1 counters on this creature, where X is the total power of creatures goaded
//! this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocEater
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::creature().for_each_opponent())
        .effect(&sequence(&[
            goad(target()),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(target()),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
