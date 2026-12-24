// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Hatchling {4}{B}{B}
//! Creature — Horror, 3/3
//!
//! Flying
//! When this creature enters, destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread ad65269e63b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkHatchling
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
