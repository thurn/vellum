// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Precision {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay {4} or sacrifice an artifact or creature.
//! Destroy target creature.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)));

pub static CARD: CardDef = Printed::DeadlyPrecision
    .additional_cost(&[CostPart::OneOf(&[
        Cost::mana(ManaCost::generic(4)),
        Cost::part(&SACRIFICE),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
