// Generated from the card store by `just card header`: notes go below the end marker.
//! Embrace Oblivion {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Destroy target creature or Spacecraft.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbraceOblivion
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Spacecraft),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
