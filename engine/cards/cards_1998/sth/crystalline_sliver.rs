// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Sliver {W}{U}
//! Creature — Sliver, 2/2
//!
//! All Slivers have shroud. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Phase draft 3f3daf6320fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
