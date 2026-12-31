//! Slimy Burrito Illusion.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::bushido(2)],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })],
);
