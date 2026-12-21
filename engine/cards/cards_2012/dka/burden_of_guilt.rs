// Generated from the card store by `just card header`: notes go below the end marker.
//! Burden of Guilt {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}: Tap enchanted creature.
// End of the generated card header.
// Phase draft 10c044b17ea0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurdenOfGuilt
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&Effect::Tap(Objects::AttachedTo)),
    ])
    .card();
