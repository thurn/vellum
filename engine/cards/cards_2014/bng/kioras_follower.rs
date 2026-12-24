// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora's Follower {G}{U}
//! Creature — Merfolk, 2/2
//!
//! {T}: Untap another target permanent.
// End of the generated card header.
// Provisional (unread d7115e104aab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiorasFollower
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))])
    .card();
