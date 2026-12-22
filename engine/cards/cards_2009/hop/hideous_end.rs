// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous End {1}{B}{B}
//! Instant
//!
//! Destroy target nonblack creature. Its controller loses 2 life.
// End of the generated card header.
// Phase draft 3802cf03c424: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HideousEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .card();
