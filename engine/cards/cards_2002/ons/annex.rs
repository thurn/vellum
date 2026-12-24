// Generated from the card store by `just card header`: notes go below the end marker.
//! Annex {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant land (Target a land as you cast this. This card enters attached to that land.)
//! You control enchanted land.
// End of the generated card header.
// Provisional (unread 43271d992727, rulings, ui): `just set debt` says what is left to settle.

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
