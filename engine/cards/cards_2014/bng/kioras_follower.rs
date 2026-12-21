// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora's Follower {G}{U}
//! Creature — Merfolk, 2/2
//!
//! {T}: Untap another target permanent.
// End of the generated card header.
// Phase draft d7115e104aab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiorasFollower
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))])
    .card();
