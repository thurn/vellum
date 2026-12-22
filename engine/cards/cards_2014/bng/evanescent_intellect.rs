// Generated from the card store by `just card header`: notes go below the end marker.
//! Evanescent Intellect {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{1}{U}, {T}: Target player mills three cards."
// End of the generated card header.
// Phase draft 7b5423435e2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvanescentIntellect
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
    ])
    .card();
