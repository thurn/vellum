// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker of Skybreak {1}{G}
//! Creature — Elf, 2/1
//!
//! {T}: Untap target creature.
// End of the generated card header.
// Phase draft 7d1159d12b1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekerOfSkybreak
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();
