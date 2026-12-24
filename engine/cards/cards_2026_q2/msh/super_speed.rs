// Generated from the card store by `just card header`: notes go below the end marker.
//! Super Speed {R}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, enchanted creature gains first strike until end of turn.
//! Enchanted creature gets +1/+0 and has haste.
// End of the generated card header.
// Provisional (unread 40c0ee6baeff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperSpeed
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .card();
