// Generated from the card store by `just card header`: notes go below the end marker.
//! Arlinn's Wolf {2}{G}
//! Creature — Wolf, 3/2
//!
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Phase draft 15970d38ec8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArlinnsWolf
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_most(2)),
    ))])
    .card();
