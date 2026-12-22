// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Spear {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has trample.
//! {2}{R}, Sacrifice this Equipment: It deals 3 damage to any target.
//! Equip {1}
// End of the generated card header.
// Phase draft 5ae2fc0db2c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningSpear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::equip(mana("{1}")),
    ])
    .card();
