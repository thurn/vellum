// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Nightstalker {3}{B}
//! Creature — Nightstalker, 2/2
//!
//! This creature can't be blocked except by black creatures.
// End of the generated card header.
// Provisional (unread dbd6dc575738, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProwlingNightstalker
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Colors(Colors::BLACK)),
    ))])
    .card();
