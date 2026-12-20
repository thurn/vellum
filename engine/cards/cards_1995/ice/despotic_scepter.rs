// Generated from the card store by `just card header`: notes go below the end marker.
//! Despotic Scepter {1}
//! Artifact
//!
//! {T}: Destroy target permanent you own. It can't be regenerated.
// End of the generated card header.
// Phase draft 96c363fc530a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DespoticScepter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Owned(&Players::You),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
