// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Landshaper {3}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Target land becomes an artifact in addition to its other types until end of turn.
// End of the generated card header.
// Phase draft 5783ffde82a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrLandshaper
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddTypes(Types::ARTIFACT)],
            Duration::EndOfTurn,
        ))])
    .card();
