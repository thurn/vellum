// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Diadem {5}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, it deals 2 damage to any target.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Phase draft d4fd326d6e84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningDiadem
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
