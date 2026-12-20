// Generated from the card store by `just card header`: notes go below the end marker.
//! Improvised Armor {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+5.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft e6b126b54c67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImprovisedArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 5)],
        }),
        Ability::cycling(mana("{3}")),
    ])
    .card();
