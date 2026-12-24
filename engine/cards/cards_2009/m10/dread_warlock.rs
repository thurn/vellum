// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Warlock {1}{B}{B}
//! Creature — Human Wizard Warlock, 2/2
//!
//! This creature can't be blocked except by black creatures.
// End of the generated card header.
// Provisional (unread 2fd15fb9506b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadWarlock
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Colors(Colors::BLACK)),
    ))])
    .card();
