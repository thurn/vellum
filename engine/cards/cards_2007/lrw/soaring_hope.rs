// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Hope {4}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, you gain 3 life.
//! Enchanted creature has flying.
//! {W}: Put this Aura on top of its owner's library.
// End of the generated card header.
// Phase draft 2605bc50b325: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoaringHope
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&gain_life(you(), 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::mana(mana("{W}")))
            .effect(&put_into_library(this(), LibraryPosition::Top)),
    ])
    .card();
