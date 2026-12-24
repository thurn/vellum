// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous End {1}{B}{B}
//! Instant
//!
//! Destroy target nonblack creature. Its controller loses 2 life.
// End of the generated card header.
// Provisional (unread 3802cf03c424, rulings, ui): `just set debt` says what is left to settle.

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
