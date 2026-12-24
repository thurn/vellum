// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Demolition {2}{B}{B}
//! Sorcery
//!
//! Destroy target creature or Vehicle.
// End of the generated card header.
// Provisional (unread febb7b83645b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringDemolition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
