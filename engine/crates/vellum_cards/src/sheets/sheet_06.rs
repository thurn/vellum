//! Sticker sheet 6, "Zombie Cheese Magician".
//!
//! {TK}{TK} — First strike
//! {TK}{TK}{TK}{TK} — Whenever this creature deals combat damage to a player, draw that many
//! cards.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })],
    &[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: carried(),
        }),
    ],
);
