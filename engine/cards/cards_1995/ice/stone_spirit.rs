// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Spirit {4}{R}
//! Creature — Elemental Spirit, 4/3
//!
//! This creature can't be blocked by creatures with flying.
// End of the generated card header.
// Provisional (unread ec646594f150, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneSpirit
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();
