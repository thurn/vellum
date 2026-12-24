// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Dunes
//! Land — Desert
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Put a -1/-1 counter on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread bf9f0af9cfea, rulings, ui): `just set debt` says what is left to settle.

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
