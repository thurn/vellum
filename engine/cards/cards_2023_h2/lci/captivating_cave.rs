// Generated from the card store by `just card header`: notes go below the end marker.
//! Captivating Cave
//! Land — Cave
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! {4}, {T}, Sacrifice this land: Put two +1/+1 counters on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread b8ca6b13297d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptivatingCave
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card();
