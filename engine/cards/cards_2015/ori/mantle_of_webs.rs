// Generated from the card store by `just card header`: notes go below the end marker.
//! Mantle of Webs {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3 and has reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 9b8e5b4007c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantleOfWebs
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
    ])
    .card();
