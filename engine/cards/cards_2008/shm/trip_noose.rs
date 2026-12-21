// Generated from the card store by `just card header`: notes go below the end marker.
//! Trip Noose {2}
//! Artifact
//!
//! {2}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 4ed6ce68ed35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TripNoose
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
