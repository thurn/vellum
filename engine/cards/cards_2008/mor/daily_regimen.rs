// Generated from the card store by `just card header`: notes go below the end marker.
//! Daily Regimen {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}{W}: Put a +1/+1 counter on enchanted creature.
// End of the generated card header.
// Phase draft a0d5aaf2c39b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DailyRegimen
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
