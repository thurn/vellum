// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Scout {G}
//! Creature — Elf Scout, 1/1
//!
//! This creature can't be blocked except by creatures with flying.
// End of the generated card header.
// Provisional (unread 92fbc0b37da6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopScout
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();
