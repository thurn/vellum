// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Teachings {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature gets +2/+2 and has "{T}: This creature deals 1 damage to any target."
// End of the generated card header.
// Phase draft 6f7131d85a7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneTeachings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
