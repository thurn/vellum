// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Intruder {1}{R}
//! Creature — Gremlin, 1/2
//!
//! Sacrifice an artifact: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft c819a378db36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousIntruder
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
