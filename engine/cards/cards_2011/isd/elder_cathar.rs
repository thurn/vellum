// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Cathar {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature dies, put a +1/+1 counter on target creature you control. If that creature is
//! a Human, put two +1/+1 counters on it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ElderCathar
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&if_else(
            Condition::Is(
                Objects::Target(SpecIx::new(0)),
                Filter::Subtype(Subtype::Human),
            ),
            &add_counters(target(), CounterKind::PlusOne, 2),
            &add_counters(target(), CounterKind::PlusOne, 1),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
