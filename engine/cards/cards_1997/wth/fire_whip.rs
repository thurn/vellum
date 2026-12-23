// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Whip {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature has "{T}: This creature deals 1 damage to any target."
//! Sacrifice this Aura: It deals 1 damage to any target.
// End of the generated card header.
// Phase draft 257b292697ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireWhip
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
