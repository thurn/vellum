// Generated from the card store by `just card header`: notes go below the end marker.
//! Fae Flight {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, enchanted creature gains hexproof until end of turn.
//! Enchanted creature gets +1/+0 and has flying.
// End of the generated card header.
// Provisional (unread 3a3dafaa625d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaeFlight
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
