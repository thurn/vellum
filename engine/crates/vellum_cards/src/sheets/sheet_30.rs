//! Sticker sheet 30, "Playable Delusionary Hydra".
//!
//! {TK}{TK} — {T}: Draw a card, then discard a card.
//! {TK}{TK}{TK}{TK} — Whenever this creature attacks, you gain 3 life and draw a card.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    &[whenever_attacks(&sequence(&[
        gain_life(you(), 3),
        draw(you(), 1),
    ]))],
);
