// Generated from the card store by `just card header`: notes go below the end marker.
//! Torture {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}{B}: Put a -1/-1 counter on enchanted creature.
// End of the generated card header.
// Provisional (unread dadf6c912c87, rulings, ui): `just set debt` says what is left to settle.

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
