// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent Hydra {X}{G}{G}
//! Creature — Hydra, 1/1
//!
//! This creature enters with X +1/+1 counters on it.
//! If one or more +1/+1 counters would be put on another creature you control, that many plus one
//! +1/+1 counters are put on it instead.
//! {T}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on another target creature
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenevolentHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::PlusOne),
        ]))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
