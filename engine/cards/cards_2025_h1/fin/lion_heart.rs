// Generated from the card store by `just card header`: notes go below the end marker.
//! Lion Heart {4}
//! Artifact — Equipment
//!
//! When this Equipment enters, it deals 2 damage to any target.
//! Equipped creature gets +2/+1.
//! Equip {2}
// End of the generated card header.
// Phase draft bf53738876e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LionHeart
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
