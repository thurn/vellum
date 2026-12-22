// Generated from the card store by `just card header`: notes go below the end marker.
//! Emerge from the Cocoon {4}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. You gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmergeFromTheCocoon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            gain_life(you(), 3),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
