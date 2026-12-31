//! Sticker sheet 22, "Cursed Firebreathing Yogurt".
//!
//! {TK}{TK} — Prowess, prowess
//! {TK}{TK}{TK}{TK}{TK} — {2}, {T}: This permanent deals 2 damage to any target.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::prowess(), Ability::prowess()],
    &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))],
);
