// Generated from the card store by `just card header`: notes go below the end marker.
//! Crux of Fate {3}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • Destroy all Dragon creatures.
//! • Destroy all non-Dragon creatures.
// End of the generated card header.
// Phase draft fec239dfedca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruxOfFate
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Dragon),
                ]))),
                &[],
            ),
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Dragon)),
                ]))),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();
