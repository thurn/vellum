//! Sticker sheet 21, "Demonic Tourist Laser".
//!
//! {TK}{TK} — Outlast {1}
//! {TK}{TK}{TK} — When this permanent dies, you get seven {TK}.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))
        .as_a_sorcery()],
    &[
        Ability::triggered(&Trigger::DIES).effect(&add_player_counters(
            you(),
            CounterKind::Ticket,
            7,
        )),
    ],
);
