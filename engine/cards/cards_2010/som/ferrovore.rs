// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferrovore {2}{R}
//! Creature — Beast, 2/2
//!
//! {R}, Sacrifice an artifact: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft 80a11d9772d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
