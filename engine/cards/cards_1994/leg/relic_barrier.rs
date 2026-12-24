// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Barrier {2}
//! Artifact
//!
//! {T}: Tap target artifact.
// End of the generated card header.
// Provisional (unread c33a3520b8b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicBarrier
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
