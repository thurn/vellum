// Generated from the card store by `just card header`: notes go below the end marker.
//! Army Ants {1}{B}{R}
//! Creature — Insect, 1/1
//!
//! {T}, Sacrifice a land: Destroy target land.
// End of the generated card header.
// Phase draft 7bb6ad28ab0e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmyAnts
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::LAND)),
    ]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&destroy(target()))])
    .card();
