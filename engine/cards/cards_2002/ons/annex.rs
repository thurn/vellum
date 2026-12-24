// Generated from the card store by `just card header`: notes go below the end marker.
//! Annex {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant land (Target a land as you cast this. This card enters attached to that land.)
//! You control enchanted land.
// End of the generated card header.
// Phase draft 43271d992727: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Annex
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
