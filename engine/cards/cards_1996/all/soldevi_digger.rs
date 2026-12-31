// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Digger {2}
//! Artifact
//!
//! {2}: Put the top card of your graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviDigger
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&put_into_library(
            Objects::GraveyardTop {
                players: &Players::You,
                filter: Filter::Any,
            },
            LibraryPosition::Bottom,
        )),
    ])
    .card();
