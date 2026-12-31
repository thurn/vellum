//! Sticker sheet 1, "Eldrazi Guacamole Tightrope".
//!
//! {TK}{TK} — Haste
//! {TK}{TK}{TK}{TK}{TK} — You may cast this card from your graveyard by paying 2 life in addition to
//! paying its other costs.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })],
    &[Ability::cast_this_from_graveyard_paying(&[CostPart::Life(
        2,
    )])],
);
