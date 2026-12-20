// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Diviner {W}
//! Creature — Fox Cleric, 0/1
//!
//! {T}: Tap target Spirit.
// End of the generated card header.
// Phase draft 5ec71473a122: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsuneDiviner
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Spirit),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
