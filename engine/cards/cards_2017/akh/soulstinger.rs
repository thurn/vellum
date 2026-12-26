// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulstinger {3}{B}
//! Creature — Scorpion Demon, 4/5
//!
//! When this creature enters, put two -1/-1 counters on target creature you control.
//! When this creature dies, you may put a -1/-1 counter on target creature for each -1/-1 counter
//! on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soulstinger
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 2)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::MinusOne,
                    count: Amount::Counters(Objects::This, CounterKind::MinusOne),
                },
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
