// Generated from the card store by `just card header`: notes go below the end marker.
//! Fault Riders {2}{R}
//! Creature — Human Soldier, 2/2
//!
//! Sacrifice a land: This creature gets +2/+0 and gains first strike until end of turn. Activate
//! only once each turn.
// End of the generated card header.
// Phase draft 7f2d453449fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaultRiders
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
