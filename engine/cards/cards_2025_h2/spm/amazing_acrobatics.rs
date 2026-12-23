// Generated from the card store by `just card header`: notes go below the end marker.
//! Amazing Acrobatics {1}{U}{U}
//! Instant
//!
//! Choose one or both —
//! • Counter target spell.
//! • Tap one or two target creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmazingAcrobatics
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&counter(target()), &[TargetSpec::spell()]),
            Mode::new(
                &Effect::Tap(target()),
                &[TargetSpec::creature().range(1, 2)],
            ),
        ],
        spree: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
