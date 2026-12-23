// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of Geth {2}
//! Artifact
//!
//! {T}, Sacrifice an artifact: Proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 5fe2140b7165: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroneOfGeth
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&Effect::Proliferate)])
    .card();
