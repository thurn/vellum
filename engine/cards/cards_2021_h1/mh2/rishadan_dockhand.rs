// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishadan Dockhand {U}
//! Creature — Merfolk, 1/2
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! {1}, {T}: Tap target land.
// End of the generated card header.
// Phase draft 4490bf71d8fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishadanDockhand
    .keywords(Keywords::ISLANDWALK)
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
