// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Force {2}{G}{G}{G}
//! Creature — Elemental, 8/8
//!
//! When this creature enters, sacrifice it unless you sacrifice three Forests.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalForce
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Forest), 3)]),
        ),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
