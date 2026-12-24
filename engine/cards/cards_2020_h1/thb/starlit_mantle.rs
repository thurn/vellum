// Generated from the card store by `just card header`: notes go below the end marker.
//! Starlit Mantle {1}{U}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature you control
//! When this Aura enters, enchanted creature gains hexproof until end of turn. (It can't be the
//! target of spells or abilities your opponents control.)
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (unread 3832e726b3ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarlitMantle
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
