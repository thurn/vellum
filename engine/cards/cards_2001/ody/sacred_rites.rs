// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Rites {W}
//! Instant
//!
//! Discard any number of cards. Creatures you control get +0/+1 until end of turn for each card
//! discarded this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredRites
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(you(), 255),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(
                &Amount::Fixed(0),
                &Amount::ThatMany,
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
