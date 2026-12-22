// Generated from the card store by `just card header`: notes go below the end marker.
//! Viscerid Armor {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! {1}{U}: Return this Aura to its owner's hand.
// End of the generated card header.
// Phase draft 25c9432c2a79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisceridArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
