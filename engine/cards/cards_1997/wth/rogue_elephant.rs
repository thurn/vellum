// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue Elephant {G}
//! Creature — Elephant, 3/3
//!
//! When this creature enters, sacrifice it unless you sacrifice a Forest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RogueElephant
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Forest))]),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
