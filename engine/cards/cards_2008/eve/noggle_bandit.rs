// Generated from the card store by `just card header`: notes go below the end marker.
//! Noggle Bandit {1}{U/R}{U/R}
//! Creature — Noggle Rogue, 2/2
//!
//! This creature can't be blocked except by creatures with defender.
// End of the generated card header.
// Provisional (unread a26bcfc8495f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoggleBandit
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::DEFENDER)),
    ))])
    .card();
