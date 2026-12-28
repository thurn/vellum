// Generated from the card store by `just card header`: notes go below the end marker.
//! Drekavac {1}{B}
//! Creature — Beast, 3/3
//!
//! When this creature enters, sacrifice it unless you discard a noncreature card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Drekavac
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::discard(Filter::Not(&Filter::Types(
            Types::CREATURE,
        )))]),
    ))])
    .card();
