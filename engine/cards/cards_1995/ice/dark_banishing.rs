// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Banishing {2}{B}
//! Instant
//!
//! Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread af05194d6cff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkBanishing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
