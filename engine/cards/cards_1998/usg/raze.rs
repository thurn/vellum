// Generated from the card store by `just card header`: notes go below the end marker.
//! Raze {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a land.
//! Destroy target land.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Raze
    .additional_cost(&[CostPart::sacrifice(land())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
