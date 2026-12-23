// Generated from the card store by `just card header`: notes go below the end marker.
//! Always Watching {1}{W}{W}
//! Enchantment
//!
//! Nontoken creatures you control get +1/+1 and have vigilance.
// End of the generated card header.
// Phase draft 733f89af200d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
