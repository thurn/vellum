// Generated from the card store by `just card header`: notes go below the end marker.
//! Unflinching Courage {1}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has trample and lifelink. (Damage dealt by the creature also
//! causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (unread aa2666dd643f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnflinchingCourage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
            ],
        }),
    ])
    .card();
