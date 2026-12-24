// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent Skin {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! {G}: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread de5cb53f293c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentSkin
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
