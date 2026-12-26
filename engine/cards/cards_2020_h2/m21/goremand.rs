// Generated from the card store by `just card header`: notes go below the end marker.
//! Goremand {4}{B}{B}
//! Creature — Demon, 5/5
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Flying
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature enters, each opponent sacrifices a creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Goremand
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[when_enters(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
