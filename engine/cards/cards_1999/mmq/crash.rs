// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash {2}{R}
//! Instant
//!
//! You may sacrifice a Mountain rather than pay this spell's mana cost.
//! Destroy target artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Mountain))],
    )])
    .card();
