// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America's Shield {2}
//! Legendary Artifact — Equipment
//!
//! Indestructible
//! Equipped creature gets +0/+8 and has vigilance.
//! Whenever equipped creature attacks, tap target creature defending player controls.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 96e4ac111ece, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainAmericasShield
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 8),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::Tap(target())),
        Ability::equip(mana("{2}")),
    ])
    .card();
