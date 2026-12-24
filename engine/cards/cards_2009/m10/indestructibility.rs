// Generated from the card store by `just card header`: notes go below the end marker.
//! Indestructibility {3}{W}
//! Enchantment — Aura
//!
//! Enchant permanent
//! Enchanted permanent has indestructible. (Effects that say "destroy" don't destroy that
//! permanent. A creature with indestructible can't be destroyed by damage.)
// End of the generated card header.
// Phase draft 521543a0ff02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Indestructibility
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
