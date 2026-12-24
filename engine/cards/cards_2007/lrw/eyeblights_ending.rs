// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight's Ending {2}{B}
//! Kindred Instant — Elf
//!
//! Destroy target non-Elf creature.
// End of the generated card header.
// Provisional (unread e2d7dc48abec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeblightsEnding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Elf)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
