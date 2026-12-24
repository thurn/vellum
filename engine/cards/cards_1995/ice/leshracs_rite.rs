// Generated from the card store by `just card header`: notes go below the end marker.
//! Leshrac's Rite {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has swampwalk. (It can't be blocked as long as defending player controls a
//! Swamp.)
// End of the generated card header.
// Provisional (unread c475e674eb19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeshracsRite
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SWAMPWALK)],
        }),
    ])
    .card();
