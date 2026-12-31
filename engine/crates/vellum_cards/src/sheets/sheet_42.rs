//! Sticker sheet 42, "Weird Angel Flame".
//!
//! {TK}{TK} — Heroic — Whenever you cast a spell that targets this permanent, put two +1/+1
//! counters on it.
//! {TK}{TK}{TK} — Protection from even mana values

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &mana_value_even(),
        ))],
    })],
);
