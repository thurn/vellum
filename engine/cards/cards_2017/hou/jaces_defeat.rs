// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Defeat {1}{U}
//! Instant
//!
//! Counter target blue spell. If it was a Jace planeswalker spell, scry 2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesDefeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::BLUE),
        ))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Jace),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
            &sequence(&[counter(target()), scry(you(), 2)]),
            &counter(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
