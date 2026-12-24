// Generated from the card store by `just card header`: notes go below the end marker.
//! Novice Dissector {3}{B}
//! Creature — Troll Warlock, 3/3
//!
//! {1}, Sacrifice another creature: Put a +1/+1 counter on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread c3e99ad7fae9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoviceDissector
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
