// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferris Wheel
//! Artifact — Attraction
//!
//! Visit — Choose target creature that hasn't been phased out with this Attraction. That creature
//! phases out until you roll a 3 or less while rolling to visit your Attractions.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerrisWheel
    .abilities(&[
        visit(&Effect::Keyword(&phase_out_until_visit_roll(target(), 3))).target(
            &TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::PhasedOutWithThis),
            ])),
        ),
    ])
    .card();
