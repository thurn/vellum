// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Favor {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, you lose 1 life.
//! Enchanted creature gets +3/+1.
// End of the generated card header.
// Provisional (unread 1e9808e7cde4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&lose_life(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
    ])
    .card();
