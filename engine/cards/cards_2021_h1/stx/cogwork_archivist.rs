// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Archivist {6}
//! Artifact Creature — Construct, 4/5
//!
//! Reach
//! {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Phase draft 3bd5d7934a9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CogworkArchivist
    .keywords(Keywords::REACH)
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom))],
    )
    .card();
