// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Dominance {1}{W}{W}
//! Artifact
//!
//! {W}, {T}: Tap target permanent.
// End of the generated card header.
// Phase draft 54beae7aa2a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScepterOfDominance
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Tap(target()))],
    )
    .card();
