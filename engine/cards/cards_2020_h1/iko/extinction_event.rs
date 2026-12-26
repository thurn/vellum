// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinction Event {3}{B}
//! Sorcery
//!
//! Choose odd or even. Exile each creature with mana value of the chosen quality. (Zero is even.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtinctionEvent
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Parity),
        exile(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Chosen(ChosenKind::Parity),
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
