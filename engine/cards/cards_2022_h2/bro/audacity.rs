// Generated from the card store by `just card header`: notes go below the end marker.
//! Audacity {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and has trample. (It can deal excess combat damage to the player
//! or planeswalker it's attacking.)
//! When this Aura is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread 7604370531bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Audacity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
