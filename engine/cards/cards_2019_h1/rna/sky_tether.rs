// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Tether {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has defender and loses flying.
// End of the generated card header.
// Provisional (unread d540ad85245b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyTether
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEFENDER),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
