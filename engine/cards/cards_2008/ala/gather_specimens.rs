// Generated from the card store by `just card header`: notes go below the end marker.
//! Gather Specimens {3}{U}{U}{U}
//! Instant
//!
//! If a creature would enter the battlefield under an opponent's control this turn, it enters under
//! your control instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatherSpecimens
    .abilities(&[Ability::spell().effect(&replace_until(
        &Replacement::enter_under(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
            Players::You,
        ),
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
