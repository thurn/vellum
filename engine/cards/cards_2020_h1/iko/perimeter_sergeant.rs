// Generated from the card store by `just card header`: notes go below the end marker.
//! Perimeter Sergeant {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature attacks, other Humans you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerimeterSergeant
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Human),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
