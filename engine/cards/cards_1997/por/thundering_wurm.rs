// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Wurm {2}{G}
//! Creature — Wurm, 4/4
//!
//! When this creature enters, sacrifice it unless you discard a land card.
// End of the generated card header.
// Provisional (unread ef581bf35a2f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingWurm
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::discard(Filter::Types(Types::LAND))]),
    ))])
    .card();
