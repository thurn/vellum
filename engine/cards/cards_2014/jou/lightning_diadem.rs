// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Diadem {5}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, it deals 2 damage to any target.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (unread d4fd326d6e84, rulings, ui): `just set debt` says what is left to settle.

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
