// Generated from the card store by `just card header`: notes go below the end marker.
//! Reito Lantern {2}
//! Artifact
//!
//! {3}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Phase draft 770bcc814b1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReitoLantern
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
