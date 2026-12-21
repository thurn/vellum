// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyaging Satyr {1}{G}
//! Creature — Satyr Druid, 1/2
//!
//! {T}: Untap target land.
// End of the generated card header.
// Phase draft 6c0a921c7ff0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagingSatyr
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
