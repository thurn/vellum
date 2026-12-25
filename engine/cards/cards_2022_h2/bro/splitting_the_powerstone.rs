// Generated from the card store by `just card header`: notes go below the end marker.
//! Splitting the Powerstone {2}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Create two tapped Powerstone tokens. If the sacrificed artifact was legendary, draw a card. (The
//! tokens are artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::SplittingThePowerstone
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tapped_tokens(you(), &POWERSTONE, 2),
        if_then(
            Condition::Is(
                Objects::Paid(CostAction::Sacrifice),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card()
    .creating(&[&POWERSTONE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
