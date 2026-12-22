// Generated from the card store by `just card header`: notes go below the end marker.
//! Live or Die {3}{B}{B}
//! Instant
//!
//! Choose one —
//! • Return target creature card from your graveyard to the battlefield.
//! • Destroy target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiveOrDie
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    yours(),
                ]))],
            ),
            Mode::new(&destroy(target()), &[TargetSpec::creature()]),
        ],
        spree: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
