// Generated from the card store by `just card header`: notes go below the end marker.
//! Scythe Tiger {G}
//! Creature — Cat, 3/2
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! When this creature enters, sacrifice it unless you sacrifice a land.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScytheTiger
    .keywords(Keywords::SHROUD)
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::LAND))]),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
