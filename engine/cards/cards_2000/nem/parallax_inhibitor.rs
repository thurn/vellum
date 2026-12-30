// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallax Inhibitor {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Put a fade counter on each permanent with fading you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParallaxInhibitor
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &add_counters(
                permanents(Filter::All(&[with_fading(), yours()])),
                CounterKind::Fade,
                1,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
