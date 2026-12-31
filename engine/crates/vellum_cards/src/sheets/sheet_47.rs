//! Sticker sheet 47, "Unstable Robot Dragon".
//!
//! {TK}{TK} — {1}: Switch this creature's power and toughness until end of turn.
//! {TK}{TK}{TK}{TK} — Whenever this creature attacks, it gets +5/+5 until end of turn.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
        this(),
        &[Modification::SwitchPt],
        Duration::EndOfTurn,
    ))],
    &[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(5, 5)],
        Duration::EndOfTurn,
    ))],
);
