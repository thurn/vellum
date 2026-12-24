// Generated from the card store by `just card header`: notes go below the end marker.
//! Always Watching {1}{W}{W}
//! Enchantment
//!
//! Nontoken creatures you control get +1/+1 and have vigilance.
// End of the generated card header.
// Provisional (unread 733f89af200d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlwaysWatching
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Token),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
