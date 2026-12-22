// Generated from the card store by `just card header`: notes go below the end marker.
//! Stickytongue Sentinel {2}{G}
//! Creature — Frog Warrior, 3/3
//!
//! Reach
//! When this creature enters, return up to one other target permanent you control to its owner's
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StickytongueSentinel
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&return_to_hand(target()))
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, yours()).other())])
    .card();
