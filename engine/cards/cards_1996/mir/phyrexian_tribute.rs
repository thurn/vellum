// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Tribute {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice two creatures.
//! Destroy target artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianTribute
    .additional_cost(&[CostPart::sacrifice_n(creature(), 2)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
