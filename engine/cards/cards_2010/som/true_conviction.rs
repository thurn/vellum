// Generated from the card store by `just card header`: notes go below the end marker.
//! True Conviction {3}{W}{W}{W}
//! Enchantment
//!
//! Creatures you control have double strike and lifelink.
// End of the generated card header.
// Phase draft a7ed68b67f8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueConviction
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(
            Keywords::DOUBLE_STRIKE.union(Keywords::LIFELINK),
        )],
    })])
    .card();
