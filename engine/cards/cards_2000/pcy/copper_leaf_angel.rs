// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper-Leaf Angel {5}
//! Artifact Creature — Angel, 2/2
//!
//! Flying
//! {T}, Sacrifice X lands: Put X +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperLeafAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_x(land()),
    ]))
    .effect(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::X,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
