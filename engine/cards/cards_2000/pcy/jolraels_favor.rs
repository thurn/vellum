// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolrael's Favor {1}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! {1}{G}: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread f5effbb99db6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JolraelsFavor
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
