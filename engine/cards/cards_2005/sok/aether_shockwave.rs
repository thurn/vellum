// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Shockwave {3}{W}
//! Instant
//!
//! Choose one —
//! • Tap all Spirits.
//! • Tap all non-Spirit creatures.
// End of the generated card header.
// Phase draft 733852791dca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherShockwave
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Tap(permanents(Filter::Subtype(Subtype::Spirit))),
            &[],
        ),
        Mode::new(
            &Effect::Tap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ]))),
            &[],
        ),
    ]))])
    .card();
