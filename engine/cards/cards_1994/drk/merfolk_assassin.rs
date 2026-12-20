// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Assassin {U}{U}
//! Creature — Merfolk Assassin, 1/2
//!
//! {T}: Destroy target creature with islandwalk.
// End of the generated card header.
// Phase draft 5a15bf5655a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkAssassin
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::ISLANDWALK),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
