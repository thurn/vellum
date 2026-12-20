// Generated from the card store by `just card header`: notes go below the end marker.
//! Concordant Crossroads {G}
//! World Enchantment
//!
//! All creatures have haste.
// End of the generated card header.
// Phase draft b3c1425ca6bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcordantCrossroads
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
