// Generated from the card store by `just card header`: notes go below the end marker.
//! Cytoshape {1}{G}{U}
//! Instant
//!
//! Choose a nonlegendary creature on the battlefield. Target creature becomes a copy of that
//! creature until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cytoshape
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose(
                you(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                ])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            become_copy(target(), those(), Duration::EndOfTurn),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
