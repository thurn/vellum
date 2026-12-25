// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Horror {1}{B}{B}
//! Creature — Horror, 4/4
//!
//! When this creature enters, sacrifice it unless you discard a creature card.
// End of the generated card header.
// Provisional (unread 5c3c6483be7a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenHorror
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::discard(Filter::Types(Types::CREATURE))]),
    ))])
    .card();
