// Generated from the card store by `just card header`: notes go below the end marker.
//! Skulltap {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skulltap
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
