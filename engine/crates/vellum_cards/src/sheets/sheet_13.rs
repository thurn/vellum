//! Unsanctioned Ancient Juggler.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[whenever_attacks(&bolster(1))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })],
);
