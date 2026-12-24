// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskmantle Operative {1}{B}
//! Creature — Human Rogue, 2/2
//!
//! This creature can't be blocked by creatures with power 4 or greater.
// End of the generated card header.
// Provisional (unread 241d272e83b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskmantleOperative
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(4)),
    ))])
    .card();
