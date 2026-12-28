// Generated from the card store by `just card header`: notes go below the end marker.
//! Rathi Dragon {2}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, sacrifice it unless you sacrifice two Mountains.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RathiDragon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2)]),
        ),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
