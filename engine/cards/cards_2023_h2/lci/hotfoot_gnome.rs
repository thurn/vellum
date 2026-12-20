// Generated from the card store by `just card header`: notes go below the end marker.
//! Hotfoot Gnome {2}{R}
//! Artifact Creature — Gnome, 3/1
//!
//! Haste
//! {T}: Another target creature gains haste until end of turn.
// End of the generated card header.
// Phase draft 33281a8327f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HotfootGnome
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
