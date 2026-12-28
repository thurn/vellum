// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok War Boar {2}{R}{R}
//! Creature — Boar Beast, 5/5
//!
//! When this creature enters, sacrifice it unless you sacrifice an artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokWarBoar
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))]),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
