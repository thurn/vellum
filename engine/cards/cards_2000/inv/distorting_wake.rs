// Generated from the card store by `just card header`: notes go below the end marker.
//! Distorting Wake {X}{U}{U}{U}
//! Sorcery
//!
//! Return X target nonland permanents to their owners' hands.
// End of the generated card header.
// Phase draft 1b44c6223c8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistortingWake
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
