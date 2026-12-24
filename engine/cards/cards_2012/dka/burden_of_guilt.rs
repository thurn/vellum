// Generated from the card store by `just card header`: notes go below the end marker.
//! Burden of Guilt {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}: Tap enchanted creature.
// End of the generated card header.
// Provisional (unread 10c044b17ea0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurdenOfGuilt
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&Effect::Tap(Objects::AttachedTo)),
    ])
    .card();
