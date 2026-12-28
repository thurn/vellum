// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindred Judgment {5}{W}{W}
//! Sorcery
//!
//! Choose a creature type. Destroy all creatures that aren't of the chosen type.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindredJudgment
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Chosen(ChosenKind::CreatureType)),
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
