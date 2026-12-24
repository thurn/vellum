// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Sliver {W}{U}
//! Creature — Sliver, 2/2
//!
//! All Slivers have shroud. (They can't be the targets of spells or abilities.)
// End of the generated card header.
// Provisional (unread 3f3daf6320fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
