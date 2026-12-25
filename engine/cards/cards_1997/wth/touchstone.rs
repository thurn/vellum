// Generated from the card store by `just card header`: notes go below the end marker.
//! Touchstone {2}
//! Artifact
//!
//! {T}: Tap target artifact you don't control.
// End of the generated card header.
// Provisional (unread e35bc2c82024, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Touchstone
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
