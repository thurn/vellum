//! Sticker sheet 35, "Yawgmoth Merfolk Soul".
//!
//! {TK}{TK} — When this permanent leaves the battlefield, target player discards a card.
//! {TK}{TK}{TK}{TK}{TK} — When this permanent leaves the battlefield, create five 1/1 white Clown
//! Robot artifact creature tokens.

use super::prelude::*;
use vellum_card_shared::tokens::CLOWN_ROBOT;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[when_leaves(&discard(target_player(), 1)).target(&TargetSpec::player())],
    &[when_leaves(&create_tokens(you(), &CLOWN_ROBOT, 5))],
)
.creating(&[&CLOWN_ROBOT]);
