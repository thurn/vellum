// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Discord {B/R}{B/R}{B/R}
//! Creature — Avatar, 5/3
//!
//! ({B/R} can be paid with either {B} or {R}.)
//! Flying
//! When this creature enters, sacrifice it unless you discard two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarOfDiscord
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::part(&CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
