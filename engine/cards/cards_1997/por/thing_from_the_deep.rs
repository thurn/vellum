// Generated from the card store by `just card header`: notes go below the end marker.
//! Thing from the Deep {6}{U}{U}{U}
//! Creature — Leviathan, 9/9
//!
//! Whenever this creature attacks, sacrifice it unless you sacrifice an Island.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThingFromTheDeep
    .abilities(&[whenever_attacks(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Island))]),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
