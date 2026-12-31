//! Sticker sheet 29, "Space Fungus Snickerdoodle".
//!
//! {TK}{TK} — Skulk
//! {TK}{TK}{TK} — Battle cry

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SKULK)],
    })],
    &[Ability::battle_cry()],
);
