// Generated from the card store by `just card header`: notes go below the end marker.
//! Rites of Refusal {1}{U}
//! Instant
//!
//! Discard any number of cards. Counter target spell unless its controller pays {3} for each card
//! discarded this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitesOfRefusal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            discard_up_to(you(), 255),
            unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Times(3, &Amount::ThatMany))),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
