// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmering Wings {U}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature has flying. (It can't be blocked except by creatures with flying or reach.)
//! {U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft 652fd7aa0f6d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmeringWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
