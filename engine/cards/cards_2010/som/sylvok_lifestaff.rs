// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvok Lifestaff {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Whenever equipped creature dies, you gain 3 life.
//! Equip {1}
// End of the generated card header.
// Phase draft ecee77c97345: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvokLifestaff
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&gain_life(you(), 3)),
        Ability::equip(mana("{1}")),
    ])
    .card();
