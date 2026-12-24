// Generated from the card store by `just card header`: notes go below the end marker.
//! Beloved Princess {W}
//! Creature — Human Noble, 1/1
//!
//! Lifelink
//! This creature can't be blocked by creatures with power 3 or greater.
// End of the generated card header.
// Provisional (unread 960453fe47b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelovedPrincess
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(3)),
    ))])
    .card();
