// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Demolition Team {2}{R}
//! Creature — Dwarf, 1/1
//!
//! {T}: Destroy target Wall.
// End of the generated card header.
// Phase draft a2c54eb7d994: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenDemolitionTeam
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&destroy(target()))])
    .card();
