// Generated from the card store by `just card header`: notes go below the end marker.
//! Contagion Clasp {2}
//! Artifact
//!
//! When this artifact enters, put a -1/-1 counter on target creature.
//! {4}, {T}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Phase draft aa75eb2cfc28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContagionClasp
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::Proliferate),
    ])
    .card();
