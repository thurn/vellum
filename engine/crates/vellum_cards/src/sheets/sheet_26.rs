//! Sticker sheet 26, "Snazzy Aether Homunculus".
//!
//! {TK}{TK} — {1}: Target creature gains all creature types until end of turn.
//! {TK}{TK}{TK} — Magecraft — Whenever you cast or copy an instant or sorcery spell, draw a card.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddEveryCreatureType],
            Duration::EndOfTurn,
        ))],
    &[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .effect(&draw(you(), 1)),
    ],
);
