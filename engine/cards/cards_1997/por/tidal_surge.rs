// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Surge {1}{U}
//! Sorcery
//!
//! Tap up to three target creatures without flying.
// End of the generated card header.
// Provisional (unread d96eb95abb99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalSurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
