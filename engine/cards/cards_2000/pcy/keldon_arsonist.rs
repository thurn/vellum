// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Arsonist {2}{R}
//! Creature — Human Soldier, 1/1
//!
//! {1}, Sacrifice two lands: Destroy target land.
// End of the generated card header.
// Phase draft 92c366b25109: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonArsonist
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_n(Filter::Types(Types::LAND), 2)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&destroy(target()))])
    .card();
