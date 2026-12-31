//! Sticker sheet 18, "Phyrexian Midway Bamboozle".
//!
//! {TK}{TK} — Whenever this creature attacks, you get {TK}.
//! {TK}{TK}{TK} — Undying

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[
        Ability::triggered(&Trigger::ATTACKS).effect(&add_player_counters(
            you(),
            CounterKind::Ticket,
            1,
        )),
    ],
    &[Ability::undying()],
);
