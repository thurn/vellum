// Generated from the card store by `just card header`: notes go below the end marker.
//! Splitskin Doll {1}{W}
//! Artifact Creature — Toy, 2/1
//!
//! When this creature enters, draw a card. Then discard a card unless you control another creature
//! with power 2 or less.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_SMALL_CREATURE: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::You),
    power_at_most(2),
])));

pub static CARD: CardDef = Printed::SplitskinDoll
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        if_then(
            Condition::Not(&exists(&ANOTHER_SMALL_CREATURE)),
            &discard(you(), 1),
        ),
    ]))])
    .card();
