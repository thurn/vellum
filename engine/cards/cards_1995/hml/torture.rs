// Generated from the card store by `just card header`: notes go below the end marker.
//! Torture {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}{B}: Put a -1/-1 counter on enchanted creature.
// End of the generated card header.
// Phase draft dadf6c912c87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Torture
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();
