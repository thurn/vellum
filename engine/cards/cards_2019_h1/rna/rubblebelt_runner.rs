// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Runner {1}{R}{G}
//! Creature — Lizard Warrior, 3/3
//!
//! This creature can't be blocked by creature tokens.
// End of the generated card header.
// Provisional (unread f18183a62686, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltRunner
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Token),
    ))])
    .card();
