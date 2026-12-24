// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Blade {1}{B}
//! Instant
//!
//! Destroy target nonblack creature.
// End of the generated card header.
// Provisional (unread 1e8e20603f30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomBlade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
