// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Word Kill {1}{B}
//! Instant
//!
//! Destroy target non-Angel, non-Demon, non-Devil, non-Dragon creature.
// End of the generated card header.
// Phase draft a5be172de994: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerWordKill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Angel)),
                Filter::Not(&Filter::Subtype(Subtype::Demon)),
                Filter::Not(&Filter::Subtype(Subtype::Devil)),
                Filter::Not(&Filter::Subtype(Subtype::Dragon)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
