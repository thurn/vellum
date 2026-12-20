// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Shadow-Watcher {B}
//! Creature — Rat Warrior, 1/1
//!
//! Sacrifice this creature: Destroy target Ninja.
// End of the generated card header.
// Phase draft 1fc127fef7e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NezumiShadowWatcher
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Ninja),
        ))
        .effect(&destroy(target()))])
    .card();
