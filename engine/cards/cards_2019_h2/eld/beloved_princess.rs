// Generated from the card store by `just card header`: notes go below the end marker.
//! Beloved Princess {W}
//! Creature — Human Noble, 1/1
//!
//! Lifelink
//! This creature can't be blocked by creatures with power 3 or greater.
// End of the generated card header.
// Phase draft 960453fe47b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelovedPrincess
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(3)),
    ))])
    .card();
