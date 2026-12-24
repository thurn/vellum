// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferrovore {2}{R}
//! Creature — Beast, 2/2
//!
//! {R}, Sacrifice an artifact: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 80a11d9772d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ferrovore
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
