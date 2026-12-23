// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim of Erebos {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{1}{B}, {T}: Target player loses 2 life."
// End of the generated card header.
// Phase draft b1d7510b136a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClaimOfErebos
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 2)),
    ])
    .card();
