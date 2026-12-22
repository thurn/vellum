// Generated from the card store by `just card header`: notes go below the end marker.
//! Split Up {1}{W}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy all tapped creatures.
//! • Destroy all untapped creatures.
// End of the generated card header.
// Phase draft 0da447177a52: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplitUp
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Tapped,
                ]))),
                &[],
            ),
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Tapped),
                ]))),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();
