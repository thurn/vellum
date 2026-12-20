// Generated from the card store by `just card header`: notes go below the end marker.
//! Epitaph Golem {5}
//! Artifact Creature — Golem, 3/5
//!
//! {2}: Put target card from your graveyard on the bottom of your library.
// End of the generated card header.
// Phase draft 0ab5d5a9077a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpitaphGolem
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
