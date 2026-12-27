// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcanum Wings {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Aura swap {2}{U} ({2}{U}: Exchange this Aura with an Aura card in your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcanumWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::aura_swap(mana("{2}{U}")),
    ])
    .card();
