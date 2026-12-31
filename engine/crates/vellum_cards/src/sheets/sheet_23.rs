//! Sticker sheet 23, "Ancestral Hot Dog Minotaur".
//!
//! {TK}{TK} — Afflict 2
//! {TK}{TK}{TK} — Flying

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::afflict(2)],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })],
);
