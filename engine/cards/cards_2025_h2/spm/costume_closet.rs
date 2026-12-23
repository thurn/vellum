// Generated from the card store by `just card header`: notes go below the end marker.
//! Costume Closet {1}{W}
//! Artifact
//!
//! This artifact enters with two +1/+1 counters on it.
//! {T}: Move a +1/+1 counter from this artifact onto target creature you control. Activate only as
//! a sorcery.
//! Whenever a modified creature you control leaves the battlefield, put a +1/+1 counter on this
//! artifact. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
const MODIFIED_CREATURE_LEAVES: Trigger = Trigger::of(
    TriggerEvent::Leaves,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Modified,
    ])),
);
pub static CARD: CardDef = Printed::CostumeCloset
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(creature_you_control()))
            .as_a_sorcery()
            .effect(&move_counter(CounterKind::PlusOne, this(), target())),
        Ability::triggered(&MODIFIED_CREATURE_LEAVES).effect(&add_counters(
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
