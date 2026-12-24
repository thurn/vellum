// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Granite {W}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature gets +0/+2.
// End of the generated card header.
// Provisional (unread 4a6510018881, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfGranite
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
    ])
    .card();
