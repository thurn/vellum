// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderbrine Rootcutters {2}{U/B}{U/B}
//! Creature — Merfolk Rogue, 3/3
//!
//! This creature can't be blocked by green creatures.
// End of the generated card header.
// Provisional (unread 126fcc30f8a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderbrineRootcutters
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::GREEN)),
    ))])
    .card();
