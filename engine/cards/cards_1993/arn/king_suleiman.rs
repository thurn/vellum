// Generated from the card store by `just card header`: notes go below the end marker.
//! King Suleiman {1}{W}
//! Creature — Human Noble, 1/1
//!
//! {T}: Destroy target Djinn or Efreet.
// End of the generated card header.
// Phase draft 60ef051e86c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingSuleiman
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Djinn),
                Filter::Subtype(Subtype::Efreet),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
