// Generated from the card store by `just card header`: notes go below the end marker.
//! Brave the Elements {W}
//! Instant
//!
//! Choose a color. White creatures you control gain protection from the chosen color until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraveTheElements
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Color),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ])),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
