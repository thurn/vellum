// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo's Burglaring {4}{U}{U}
//! Sorcery
//!
//! For each opponent, gain control of up to one target artifact that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BilbosBurglaring
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                .for_each_opponent(),
        )
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
