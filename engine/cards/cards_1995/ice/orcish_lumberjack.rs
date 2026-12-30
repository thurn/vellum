// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Lumberjack {R}
//! Creature — Orc, 1/1
//!
//! {T}, Sacrifice a Forest: Add three mana in any combination of {R} and/or {G}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishLumberjack
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Forest)),
        ]),
        &[Term::each_of(
            (1 << ManaColor::Red.index()) | (1 << ManaColor::Green.index()),
            3,
        )],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
