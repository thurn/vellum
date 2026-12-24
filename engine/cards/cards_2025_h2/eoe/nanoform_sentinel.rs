// Generated from the card store by `just card header`: notes go below the end marker.
//! Nanoform Sentinel {2}{U}
//! Artifact Creature — Robot, 3/2
//!
//! Whenever this creature becomes tapped, untap another target permanent. This ability triggers
//! only once each turn.
// End of the generated card header.
// Provisional (unread 341723dde5dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NanoformSentinel
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .triggers_once_each_turn()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))])
    .card();
