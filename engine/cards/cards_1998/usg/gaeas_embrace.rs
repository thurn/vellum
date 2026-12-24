// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Embrace {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has trample.
//! {G}: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread 318208b0fac0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
