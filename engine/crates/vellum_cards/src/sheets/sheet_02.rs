//! Sticker sheet 2, "Trendy Circus Pirate".
//!
//! {TK}{TK} — Deathtouch
//! {TK}{TK}{TK}{TK}{TK} — Whenever this creature deals combat damage to a player, create that many
//! 1/1 green Squirrel creature tokens.

use super::prelude::*;
use vellum_card_shared::tokens::SQUIRREL;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })],
    &[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens_arriving(
        you(),
        &SQUIRREL,
        carried(),
        Arrival::NONE,
    ))],
)
.creating(&[&SQUIRREL]);
