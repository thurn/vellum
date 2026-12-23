// Generated from the card store by `just card header`: notes go below the end marker.
//! Judge Magister Gabranth {W}{B}
//! Legendary Creature — Human Advisor Knight, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever another creature or artifact you control dies, put a +1/+1 counter on Judge Magister
//! Gabranth.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ]),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::JudgeMagisterGabranth
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
