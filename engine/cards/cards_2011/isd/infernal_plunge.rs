// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Plunge {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Add {R}{R}{R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalPlunge
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(3),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
