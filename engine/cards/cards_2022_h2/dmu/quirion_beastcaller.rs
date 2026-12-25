// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Beastcaller {1}{G}
//! Creature — Dryad Warrior, 2/2
//!
//! Whenever you cast a creature spell, put a +1/+1 counter on this creature.
//! When this creature dies, distribute X +1/+1 counters among any number of target creatures you
//! control, where X is the number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::QuirionBeastcaller
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .range(0, u8::MAX),
            )
            .effect(&Effect::AddCounters {
                objects: Objects::Target(SpecIx::new(0)),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::Counters(Objects::This, CounterKind::PlusOne)),
                },
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
