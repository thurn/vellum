// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black
//! creatures.)
// End of the generated card header.
// Provisional (unread 172c506a711e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fear
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
    ])
    .card();
