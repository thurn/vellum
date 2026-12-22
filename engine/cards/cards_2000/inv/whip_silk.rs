// Generated from the card store by `just card header`: notes go below the end marker.
//! Whip Silk {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has reach. (It can block creatures with flying.)
//! {G}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft 7cfe61cc03b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhipSilk
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&return_to_hand(this())),
    ])
    .card();
