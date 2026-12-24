// Generated from the card store by `just card header`: notes go below the end marker.
//! Set Adrift {5}{U}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Put target nonland permanent on top of its owner's library.
// End of the generated card header.
// Provisional (unread 7d2e0500e711, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetAdrift
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
