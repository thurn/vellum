// Generated from the card store by `just card header`: notes go below the end marker.
//! Swiftfoot Boots {2}
//! Artifact — Equipment
//!
//! Equipped creature has hexproof and haste. (It can't be the target of spells or abilities your
//! opponents control. It can attack and {T} no matter when it came under your control.)
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftfootBoots
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::HASTE),
            )],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
