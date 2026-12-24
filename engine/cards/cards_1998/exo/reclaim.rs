// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclaim {G}
//! Instant
//!
//! Put target card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (unread 33b6fc1dad8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reclaim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
