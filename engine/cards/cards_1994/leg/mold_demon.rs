// Generated from the card store by `just card header`: notes go below the end marker.
//! Mold Demon {5}{B}{B}
//! Creature — Fungus Demon, 6/6
//!
//! When this creature enters, sacrifice it unless you sacrifice two Swamps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldDemon
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Swamp), 2)]),
        ),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
