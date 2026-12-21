// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant's Machine {2}
//! Artifact
//!
//! {4}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 94568606f2dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantsMachine
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
