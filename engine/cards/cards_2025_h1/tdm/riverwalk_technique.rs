// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverwalk Technique {3}{U}
//! Instant
//!
//! Choose one —
//! • The owner of target nonland permanent puts it on their choice of the top or bottom of their
//! library.
//! • Counter target noncreature spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverwalkTechnique
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        spree: false,
        escalate: ManaCost::NONE,
        shared: None,
        modes: &[
            Mode::new(
                &put_into_library(target(), LibraryPosition::TopOrBottom),
                &[TargetSpec::permanent(nonland())],
            ),
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(TargetKind::Spell, noncreature())],
            ),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
