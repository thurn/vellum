// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivisection {3}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vivisection
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
