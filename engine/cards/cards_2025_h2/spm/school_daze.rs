// Generated from the card store by `just card header`: notes go below the end marker.
//! School Daze {3}{U}{U}
//! Instant
//!
//! Choose one —
//! • Do Homework — Draw three cards.
//! • Fight Crime — Counter target spell. Draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SchoolDaze
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        shared: None,
        spree: false,
        escalate: ManaCost::NONE,
        modes: &[
            Mode::new(&draw(you(), 3), &[]).costed(ManaCost::NONE, Some("Do Homework")),
            Mode::new(
                &sequence(&[counter(target()), draw(you(), 1)]),
                &[TargetSpec::spell()],
            )
            .costed(ManaCost::NONE, Some("Fight Crime")),
        ],
    })])
    .card();
