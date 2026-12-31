//! Sticker sheet 33, "Primal Elder Kitty".
//!
//! {TK}{TK} — {1}: This creature gets +1/-1 until end of turn.
//! {TK}{TK}{TK} — When this creature dies, you may put X +1/+1 counters on target creature, where X
//! is this creature's power.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, -1)],
        Duration::EndOfTurn,
    ))],
    &[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::This),
            },
        ))
        .where_x()],
);
