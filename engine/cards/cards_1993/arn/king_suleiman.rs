// Generated from the card store by `just card header`: notes go below the end marker.
//! King Suleiman {1}{W}
//! Creature — Human Noble, 1/1
//!
//! {T}: Destroy target Djinn or Efreet.
// End of the generated card header.
// Provisional (unread 60ef051e86c5, rulings, ui): `just set debt` says what is left to settle.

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
