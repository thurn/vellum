// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Down {1}{B}
//! Instant
//!
//! Destroy target nonlegendary creature.
// End of the generated card header.
// Provisional (unread c215dc08317a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
