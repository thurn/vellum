//! Sticker sheet 48, "Werewolf Lightning Mage".
//!
//! {TK}{TK} — Landfall — Whenever a land enters under your control, put a +1/+1 counter on this
//! permanent.
//! {TK}{TK}{TK}{TK} — Whenever a creature blocks this creature, that creature gets -4/-4 until end
//! of turn.

use super::prelude::*;
use vellum_card::Subject;

const LAND_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
const BLOCKED: Trigger = Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE));

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::triggered(&LAND_ENTERS)
    .landfall()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))],
    &[
        Ability::triggered(&BLOCKED).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        )),
    ],
);
