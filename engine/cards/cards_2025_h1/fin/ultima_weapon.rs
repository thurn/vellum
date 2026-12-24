// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultima Weapon {7}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature attacks, destroy target creature an opponent controls.
//! Equipped creature gets +7/+7.
//! Equip {7}
// End of the generated card header.
// Provisional (unread bb4c97e0b93e, rulings, ui): `just set debt` says what is left to settle.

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
