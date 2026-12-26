// Generated from the card store by `just card header`: notes go below the end marker.
//! In Bolas's Clutches {4}{U}{U}
//! Legendary Enchantment — Aura
//!
//! Enchant permanent
//! You control enchanted permanent.
//! Enchanted permanent is legendary.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InBolassClutches
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::Control,
                Modification::AddSupertypes(Supertypes::LEGENDARY),
            ],
        }),
    ])
    .card();
