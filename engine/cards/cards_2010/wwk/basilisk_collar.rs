// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilisk Collar {1}
//! Artifact — Equipment
//!
//! Equipped creature has deathtouch and lifelink. (Any amount of damage it deals to a creature is
//! enough to destroy it. Damage dealt by this creature also causes you to gain that much life.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasiliskCollar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
