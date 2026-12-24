// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebuking Ceremony {3}{G}{G}
//! Sorcery
//!
//! Put two target artifacts on top of their owners' libraries.
// End of the generated card header.
// Provisional (unread b8eb508bd74a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RebukingCeremony
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
