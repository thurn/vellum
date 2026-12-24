// Generated from the card store by `just card header`: notes go below the end marker.
//! Conquer {3}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! You control enchanted land.
// End of the generated card header.
// Provisional (unread 832748469751, rulings, ui): `just set debt` says what is left to settle.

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
