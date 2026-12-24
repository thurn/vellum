// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil Presence {B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a Swamp.
// End of the generated card header.
// Provisional (unread 57edbeb46e11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvilPresence
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
        }),
    ])
    .card();
