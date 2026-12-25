// Generated from the card store by `just card header`: notes go below the end marker.
//! Tall as a Beanstalk {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3, has reach, and is a Giant in addition to its other types.
// End of the generated card header.
// Provisional (unread db7d47ef5fff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TallAsABeanstalk
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::REACH),
                Modification::AddSubtype(Subtype::Giant),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
