// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorform {4}{U}{U}
//! Instant
//!
//! Each nonland permanent you control becomes a copy of target non-Aura permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mirrorform
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Subtype(Subtype::Aura)),
        ))
        .effect(&become_copy(
            permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ])),
            target(),
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
