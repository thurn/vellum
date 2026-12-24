// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossification {5}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature gets +20/+20.
// End of the generated card header.
// Provisional (unread 2d6e82f95907, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Colossification
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(20, 20)],
        }),
    ])
    .card();
