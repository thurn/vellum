// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercenary Knight {2}{B}
//! Creature — Human Mercenary Knight, 4/4
//!
//! When this creature enters, sacrifice it unless you discard a creature card.
// End of the generated card header.
// Provisional (unread bd8894d2d87e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercenaryKnight
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::discard(Filter::Types(Types::CREATURE))]),
    ))])
    .card();
