// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbiter of Woe {4}{B}{B}
//! Creature — Demon, 5/4
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Flying
//! When this creature enters, each opponent discards a card and loses 2 life. You draw a card and
//! gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArbiterOfWoe
    .keywords(Keywords::FLYING)
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[when_enters(&sequence(&[
        discard(each_opponent(), 1),
        lose_life(each_opponent(), 2),
        draw(you(), 1),
        gain_life(you(), 2),
    ]))])
    .card();
