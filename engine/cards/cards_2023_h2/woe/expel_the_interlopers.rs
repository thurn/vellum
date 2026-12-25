// Generated from the card store by `just card header`: notes go below the end marker.
//! Expel the Interlopers {3}{W}{W}
//! Sorcery
//!
//! Choose a number between 0 and 10. Destroy all creatures with power greater than or equal to the
//! chosen number.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpelTheInterlopers
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::Number { min: 0, max: 10 },
            among: None,
        },
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::Power,
                Comparison::AtLeast,
                StatValue::Amount(&Amount::ChosenNumber),
            ),
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
