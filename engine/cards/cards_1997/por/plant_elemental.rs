// Generated from the card store by `just card header`: notes go below the end marker.
//! Plant Elemental {1}{G}
//! Creature — Plant Elemental, 3/4
//!
//! When this creature enters, sacrifice it unless you sacrifice a Forest.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlantElemental
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Forest))]),
        ),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
