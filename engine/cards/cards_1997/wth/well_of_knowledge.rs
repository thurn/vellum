// Generated from the card store by `just card header`: notes go below the end marker.
//! Well of Knowledge {3}
//! Artifact
//!
//! {2}: Draw a card. Any player may activate this ability but only during their draw step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellOfKnowledge
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .effect(&draw(you(), 1))
        .any_player()
        .only_if(&during(Some(Players::You), TurnPoint::Step(TurnStep::Draw)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
