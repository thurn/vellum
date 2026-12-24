// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Gift {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature has flying.
// End of the generated card header.
// Provisional (unread 210a0f688731, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicGift
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
