// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultima Weapon {7}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature attacks, destroy target creature an opponent controls.
//! Equipped creature gets +7/+7.
//! Equip {7}
// End of the generated card header.
// Phase draft bb4c97e0b93e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimaWeapon
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&destroy(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(7, 7)],
        }),
        Ability::equip(mana("{7}")),
    ])
    .card();
