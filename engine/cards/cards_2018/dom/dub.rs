// Generated from the card store by `just card header`: notes go below the end marker.
//! Dub {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2, has first strike, and is a Knight in addition to its other types.
//! (It deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (unread 5e381d2560f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dub
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddSubtype(Subtype::Knight),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
