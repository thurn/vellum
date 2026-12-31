//! Narrow-Minded Baloney Fireworks.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[whenever_attacks(&gain_life(you(), 2))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(
            Keywords::VIGILANCE.union(Keywords::REACH),
        )],
    })],
);
