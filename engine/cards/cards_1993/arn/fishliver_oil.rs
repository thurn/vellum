// Generated from the card store by `just card header`: notes go below the end marker.
//! Fishliver Oil {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature has islandwalk. (It can't be blocked as long as defending player controls an
//! Island.)
// End of the generated card header.
// Provisional (unread 0ec6bc02aa04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FishliverOil
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::ISLANDWALK)],
        }),
    ])
    .card();
