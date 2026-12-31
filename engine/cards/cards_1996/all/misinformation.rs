// Generated from the card store by `just card header`: notes go below the end marker.
//! Misinformation {B}
//! Instant
//!
//! Put up to three target cards from an opponent's graveyard on top of their library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Misinformation
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            )
            .same_owner(),
        )
        .effect(&put_into_library(
            target(),
            LibraryPosition::TopAnyOrderByController,
        ))])
    .card();
