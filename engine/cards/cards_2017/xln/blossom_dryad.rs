// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossom Dryad {2}{G}
//! Creature — Dryad, 2/2
//!
//! {T}: Untap target land.
// End of the generated card header.
// Phase draft 37d9c8f88f3c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlossomDryad
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
