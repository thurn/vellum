// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Sword {7}
//! Artifact — Equipment
//!
//! When this Equipment enters, destroy target permanent.
//! Equipped creature gets +3/+3.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 1380725ab402: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeteorSword
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&destroy(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
