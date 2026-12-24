// Generated from the card store by `just card header`: notes go below the end marker.
//! Uproot {3}{G}
//! Sorcery — Arcane
//!
//! Put target land on top of its owner's library.
// End of the generated card header.
// Provisional (unread 3b82c0bba4e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Uproot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
