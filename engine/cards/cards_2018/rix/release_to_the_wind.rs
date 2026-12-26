// Generated from the card store by `just card header`: notes go below the end marker.
//! Release to the Wind {2}{U}
//! Instant
//!
//! Exile target nonland permanent. For as long as that card remains exiled, its owner may cast it
//! without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReleaseToTheWind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                owner_of(those()),
                those(),
                Duration::Indefinite,
                CastTerms::FREE,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
