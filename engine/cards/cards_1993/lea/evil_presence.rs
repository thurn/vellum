// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil Presence {B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a Swamp.
// End of the generated card header.
// Phase draft 57edbeb46e11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
