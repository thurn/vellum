// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon of Catastrophes {2}{B}{B}
//! Creature — Demon, 6/6
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Flying, trample
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonOfCatastrophes
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[])
    .card();
