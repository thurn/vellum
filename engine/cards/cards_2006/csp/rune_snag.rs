// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune Snag {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2} plus an additional {2} for each card named
//! Rune Snag in each graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneSnag
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Plus(
                2,
                &Amount::Times(
                    2,
                    &Amount::Count(&Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::Named("Rune Snag"),
                    }),
                ),
            ))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
