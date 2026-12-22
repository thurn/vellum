// Generated from the card store by `just card header`: notes go below the end marker.
//! Intangible Virtue {1}{W}
//! Enchantment
//!
//! Creature tokens you control get +1/+1 and have vigilance.
// End of the generated card header.
// Phase draft cdd7bf691af3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
