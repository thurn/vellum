// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Noble {1}{B}
//! Creature — Human Noble, 2/2
//!
//! {2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalevolentNoble
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            creature(),
        ]))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
