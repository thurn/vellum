// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Deformity {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has intimidate. (It can't be blocked except by artifact creatures and/or
//! creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread c625e961a8d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruesomeDeformity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        }),
    ])
    .card();
