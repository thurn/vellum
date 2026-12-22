// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Obelisk {3}
//! Artifact
//!
//! {T}: Add {C}.
//! {7}, {T}, Sacrifice this artifact: Destroy target permanent.
// End of the generated card header.
// Phase draft b6c500de5f80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableObelisk
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&destroy(target())),
    ])
    .card();
