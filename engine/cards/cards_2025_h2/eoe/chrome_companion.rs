// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Companion {2}
//! Artifact Creature — Dog, 2/1
//!
//! Whenever this creature becomes tapped, you gain 1 life.
//! {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Phase draft dd995afc6912: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeCompanion
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
