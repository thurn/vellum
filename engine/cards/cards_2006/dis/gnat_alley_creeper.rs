// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnat Alley Creeper {2}{R}
//! Creature — Human Rogue, 3/1
//!
//! This creature can't be blocked by creatures with flying.
// End of the generated card header.
// Provisional (unread a12e656203a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnatAlleyCreeper
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();
