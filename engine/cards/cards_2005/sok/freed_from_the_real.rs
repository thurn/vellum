// Generated from the card store by `just card header`: notes go below the end marker.
//! Freed from the Real {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {U}: Tap enchanted creature.
//! {U}: Untap enchanted creature.
// End of the generated card header.
// Provisional (unread 2c32a8c08e26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreedFromTheReal
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Tap(Objects::AttachedTo)),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(Objects::AttachedTo)),
    ])
    .card();
