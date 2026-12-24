// Generated from the card store by `just card header`: notes go below the end marker.
//! Intangible Virtue {1}{W}
//! Enchantment
//!
//! Creature tokens you control get +1/+1 and have vigilance.
// End of the generated card header.
// Provisional (unread cdd7bf691af3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntangibleVirtue
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Token,
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
