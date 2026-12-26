// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Stealthsuit {2}
//! Artifact — Equipment
//!
//! Equipped creature has shroud. (It can't be the target of spells or abilities.)
//! {U}{U}: Attach this Equipment to target creature you control.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 65fefbd0b6d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokStealthsuit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::activated(Cost::mana(mana("{U}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{1}")),
    ])
    .card();
