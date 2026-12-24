// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptid Inspector {2}{G}
//! Creature — Elf Warrior, 2/3
//!
//! Vigilance
//! Whenever a face-down permanent you control enters and whenever this creature or another
//! permanent you control is turned face up, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const TURNED_UP: Trigger = Trigger::of(TriggerEvent::TurnedFaceUp, Subject::ThisOr(yours()));
const ENTERS_OR_TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::FaceDown, yours()])),
)
.also(&TURNED_UP);

pub static CARD: CardDef = Printed::CryptidInspector
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&ENTERS_OR_TURNED_UP).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
