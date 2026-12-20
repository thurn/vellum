// Generated from the card store by `just card header`: notes go below the end marker.
//! Nanoform Sentinel {2}{U}
//! Artifact Creature — Robot, 3/2
//!
//! Whenever this creature becomes tapped, untap another target permanent. This ability triggers
//! only once each turn.
// End of the generated card header.
// Phase draft 341723dde5dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NanoformSentinel
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .triggers_once_each_turn()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))])
    .card();
