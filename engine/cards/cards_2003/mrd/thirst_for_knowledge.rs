// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirst for Knowledge {2}{U}
//! Instant
//!
//! Draw three cards. Then discard two cards unless you discard an artifact card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirstForKnowledge
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        unless(
            &discard(you(), 2),
            you(),
            Cost::part(&CostPart::discard(Filter::Types(Types::ARTIFACT))),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
