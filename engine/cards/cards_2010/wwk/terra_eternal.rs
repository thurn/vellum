// Generated from the card store by `just card header`: notes go below the end marker.
//! Terra Eternal {2}{W}
//! Enchantment
//!
//! All lands have indestructible.
// End of the generated card header.
// Phase draft a19ae4ac124d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerraEternal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::LAND)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
