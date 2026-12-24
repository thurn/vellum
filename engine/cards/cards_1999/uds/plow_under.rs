// Generated from the card store by `just card header`: notes go below the end marker.
//! Plow Under {3}{G}{G}
//! Sorcery
//!
//! Put two target lands on top of their owners' libraries.
// End of the generated card header.
// Provisional (unread 976820c81e25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlowUnder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
