// Generated from the card store by `just card header`: notes go below the end marker.
//! Argentum Armor {6}
//! Artifact — Equipment
//!
//! Equipped creature gets +6/+6.
//! Whenever equipped creature attacks, destroy target permanent.
//! Equip {6}
// End of the generated card header.
// Phase draft bf78826de966: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgentumArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(6, 6)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target())),
        Ability::equip(mana("{6}")),
    ])
    .card();
