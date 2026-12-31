//! Sticker sheet 10, "Spooky Clown Mox".
//!
//! {TK}{TK} — Vigilance
//! {TK}{TK}{TK}{TK} — {1}, {T}: Tap target creature.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })],
    &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))],
);
