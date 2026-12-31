// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Cannibal {1}{B}{B}
//! Creature — Spike, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature enters, move all +1/+1 counters from all creatures onto it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikeCannibal
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        when_enters(&Effect::Keyword(&KeywordEffect::MoveAllCountersOfKind {
            from: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            to: Objects::This,
            kind: CounterKind::PlusOne,
        })),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
