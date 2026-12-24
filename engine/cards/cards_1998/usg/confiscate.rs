// Generated from the card store by `just card header`: notes go below the end marker.
//! Confiscate {4}{U}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! You control enchanted permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Confiscate
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
