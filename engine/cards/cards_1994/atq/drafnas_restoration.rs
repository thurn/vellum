// Generated from the card store by `just card header`: notes go below the end marker.
//! Drafna's Restoration {U}
//! Sorcery
//!
//! Put any number of target artifact cards from target player's graveyard on top of their library
//! in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrafnasRestoration
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::Types(Types::ARTIFACT),
            )
            .owned_by_target(0),
        ])
        .effect(&put_into_library(
            nth_target(1),
            LibraryPosition::TopAnyOrderByController,
        ))])
    .card();
