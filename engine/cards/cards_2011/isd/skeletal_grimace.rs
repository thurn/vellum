// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Grimace {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has "{B}: Regenerate this creature."
// End of the generated card header.
// Phase draft e1675f542402: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletalGrimace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
