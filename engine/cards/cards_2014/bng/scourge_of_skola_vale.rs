// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Skola Vale {2}{G}
//! Creature — Hydra, 0/0
//!
//! Trample
//! This creature enters with two +1/+1 counters on it.
//! {T}, Sacrifice another creature: Put a number of +1/+1 counters on this creature equal to the
//! sacrificed creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfSkolaVale
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ]))
        .effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
