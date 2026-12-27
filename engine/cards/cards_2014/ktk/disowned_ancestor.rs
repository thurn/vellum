// Generated from the card store by `just card header`: notes go below the end marker.
//! Disowned Ancestor {B}
//! Creature — Spirit Warrior, 0/4
//!
//! Outlast {1}{B} ({1}{B}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisownedAncestor
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
