// Generated from the card store by `just card header`: notes go below the end marker.
//! Distorting Wake {X}{U}{U}{U}
//! Sorcery
//!
//! Return X target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread 1b44c6223c8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistortingWake
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
