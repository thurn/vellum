// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironhoof Ox {3}{G}{G}
//! Creature — Ox, 4/4
//!
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 147345d848bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronhoofOx
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtMost(1),
    ))])
    .card();
