// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Dunes
//! Land — Desert
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Put a -1/-1 counter on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft bf9f0af9cfea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingDunes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
