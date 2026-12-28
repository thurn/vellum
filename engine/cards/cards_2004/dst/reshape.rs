// Generated from the card store by `just card header`: notes go below the end marker.
//! Reshape {X}{U}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Search your library for an artifact card with mana value X or less, put it onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reshape
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most_x()]),
        Found::OntoBattlefield,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
