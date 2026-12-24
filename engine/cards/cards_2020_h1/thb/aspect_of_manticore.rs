// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Manticore {2}{R}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, enchanted creature gains first strike until end of turn.
//! Enchanted creature gets +2/+0.
// End of the generated card header.
// Provisional (unread ec3a417879ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspectOfManticore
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
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();
