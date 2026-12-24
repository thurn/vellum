// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Spite {1}{B}{B}
//! Instant
//!
//! Destroy two target nonblack creatures. You lose 5 life.
// End of the generated card header.
// Provisional (unread 8bdef453a8df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessSpite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), lose_life(you(), 5)]))])
    .card();
