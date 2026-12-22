// Generated from the card store by `just card header`: notes go below the end marker.
//! Shard of Broken Glass {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Whenever equipped creature attacks, you may mill two cards.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 0e425cf6a0d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardOfBrokenGlass
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(you(), &mill(you(), 2))),
        Ability::equip(mana("{1}")),
    ])
    .card();
