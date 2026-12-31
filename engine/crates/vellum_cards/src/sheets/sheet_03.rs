//! Sticker sheet 3, "Night Brushwagg Ringmaster".
//!
//! {TK}{TK} — Menace
//! {TK}{TK}{TK} — Persist

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })],
    &[Ability::persist()],
);
