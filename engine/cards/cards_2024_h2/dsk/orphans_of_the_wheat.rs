// Generated from the card store by `just card header`: notes go below the end marker.
//! Orphans of the Wheat {1}{W}
//! Creature — Human, 2/1
//!
//! Whenever this creature attacks, tap any number of untapped creatures you control. This creature
//! gets +1/+1 until end of turn for each creature tapped this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrphansOfTheWheat
    .abilities(&[whenever_attacks(&sequence(&[
        choose_any_number(
            you(),
            permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Not(&Filter::Tapped),
            ])),
            Prompt::new(Purpose::Choose),
        ),
        Effect::Tap(those()),
        modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::ThatMany,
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
