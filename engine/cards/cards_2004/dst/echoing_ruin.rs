// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Ruin {1}{R}
//! Sorcery
//!
//! Destroy target artifact and all other artifacts with the same name as that artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoingRuin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(Objects::And(
            &target(),
            &Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::SameNameAs(&target()),
            ]))),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
