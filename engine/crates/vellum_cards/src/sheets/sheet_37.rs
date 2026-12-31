//! Sticker sheet 37, "Squishy Sphinx Ninja".
//!
//! {TK}{TK} — Ward {2}
//! {TK}{TK}{TK}{TK} — Provoke

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::ward(Cost::mana(ManaCost::generic(2)))],
    &[Ability::PROVOKE],
);
