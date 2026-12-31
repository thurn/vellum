//! Sticker sheet 20, "Jetpack Death Seltzer".
//!
//! {TK}{TK} — Trample
//! {TK}{TK}{TK} — {3}: Monstrosity 3.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })],
    &[Ability::activated(Cost::mana(mana("{3}"))).effect(&monstrosity(3))],
);
