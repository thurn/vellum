// Generated from the card store by `just card header`: notes go below the end marker.
//! The Black Arrow {3}
//! Legendary Artifact — Equipment
//!
//! Flash
//! When The Black Arrow enters, it deals 1 damage to any target. If a Dragon is dealt damage this
//! way, destroy it.
//! Equipped creature gets +1/+1 and has reach.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBlackArrow
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[
            deal_damage_to_any_target(1),
            if_then(
                Condition::Is(Objects::Those, Filter::Subtype(Subtype::Dragon)),
                &destroy(those()),
            ),
        ]))
        .target(&TargetSpec::any_target()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
