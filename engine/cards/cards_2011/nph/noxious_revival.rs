// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Revival {G/P}
//! Instant
//!
//! ({G/P} can be paid with either {G} or 2 life.)
//! Put target card from a graveyard on top of its owner's library.
// End of the generated card header.
// Provisional (unread 5f0639244d78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousRevival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
