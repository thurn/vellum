// Generated from the card store by `just card header`: notes go below the end marker.
//! Trenching Steed {3}{W}
//! Creature — Horse Rebel, 2/3
//!
//! Sacrifice a land: This creature gets +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread cad8baa803f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrenchingSteed
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
