// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Intent {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicIntent
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
