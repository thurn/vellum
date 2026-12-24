// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb Trawler {2}
//! Artifact Creature — Golem, 0/4
//!
//! {2}: Put target card from your graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (unread 6ddb02a83523, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombTrawler
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
