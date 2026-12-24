// Generated from the card store by `just card header`: notes go below the end marker.
//! Army Ants {1}{B}{R}
//! Creature — Insect, 1/1
//!
//! {T}, Sacrifice a land: Destroy target land.
// End of the generated card header.
// Provisional (unread 7bb6ad28ab0e, rulings, ui): `just set debt` says what is left to settle.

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
