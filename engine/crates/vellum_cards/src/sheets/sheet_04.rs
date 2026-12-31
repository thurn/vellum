//! Sticker sheet 4, "Urza's Dark Cannonball".
//!
//! {TK}{TK} — Exalted, exalted
//! {TK}{TK}{TK} — Shadow

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::exalted(), Ability::exalted()],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHADOW)],
    })],
);
