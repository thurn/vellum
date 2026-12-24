// Generated from the card store by `just card header`: notes go below the end marker.
//! Reinforcements {W}
//! Instant
//!
//! Put up to three target creature cards from your graveyard on top of your library.
// End of the generated card header.
// Provisional (unread 7d16244abc11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reinforcements
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
