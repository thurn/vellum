//! Sticker sheet 8, "Happy Dead Squirrel".
//!
//! {TK}{TK} — {T}: Add {C}{C}. Spend this mana only to cast noncreature spells.
//! {TK}{TK}{TK} — Infect

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ManaRestriction {
            cast: noncreature(),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INFECT)],
    })],
);
