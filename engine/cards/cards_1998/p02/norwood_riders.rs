// Generated from the card store by `just card header`: notes go below the end marker.
//! Norwood Riders {3}{G}
//! Creature — Elf, 3/3
//!
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 94d080e1b080, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorwoodRiders
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtMost(1),
    ))])
    .card();
