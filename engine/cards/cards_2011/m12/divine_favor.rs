// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Favor {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, you gain 3 life.
//! Enchanted creature gets +1/+3.
// End of the generated card header.
// Provisional (unread c7fe7d02c292, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&gain_life(you(), 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 3)],
        }),
    ])
    .card();
