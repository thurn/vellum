// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Divination {3}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodDivination
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
