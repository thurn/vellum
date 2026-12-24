// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Horror {1}{B}
//! Creature — Dauthi Horror, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! This creature can't be blocked by white creatures.
// End of the generated card header.
// Provisional (unread 9de41cb7cdb8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiHorror
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::WHITE)),
    ))])
    .card();
