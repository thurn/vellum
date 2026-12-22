// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolrael's Favor {1}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! {1}{G}: Regenerate enchanted creature.
// End of the generated card header.
// Phase draft f5effbb99db6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JolraelsFavor
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
