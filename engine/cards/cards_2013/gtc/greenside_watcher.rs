// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenside Watcher {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! {T}: Untap target Gate.
// End of the generated card header.
// Phase draft 09430e462619: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreensideWatcher
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Gate),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
