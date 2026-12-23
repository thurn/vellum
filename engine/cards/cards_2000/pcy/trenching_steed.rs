// Generated from the card store by `just card header`: notes go below the end marker.
//! Trenching Steed {3}{W}
//! Creature — Horse Rebel, 2/3
//!
//! Sacrifice a land: This creature gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft cad8baa803f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
