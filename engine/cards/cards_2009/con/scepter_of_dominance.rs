// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Dominance {1}{W}{W}
//! Artifact
//!
//! {W}, {T}: Tap target permanent.
// End of the generated card header.
// Provisional (unread 54beae7aa2a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScepterOfDominance
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Tap(target()))],
    )
    .card();
