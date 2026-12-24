// Generated from the card store by `just card header`: notes go below the end marker.
//! Conquer {3}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! You control enchanted land.
// End of the generated card header.
// Phase draft 832748469751: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Conquer
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
