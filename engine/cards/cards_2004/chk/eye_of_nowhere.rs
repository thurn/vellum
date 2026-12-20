// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Nowhere {U}{U}
//! Sorcery — Arcane
//!
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft bd29fb262f19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfNowhere
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .card();
