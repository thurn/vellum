// Generated from the card store by `just card header`: notes go below the end marker.
//! Audacious Infiltrator {1}{W}
//! Creature — Dwarf Rogue, 3/1
//!
//! This creature can't be blocked by artifact creatures.
// End of the generated card header.
// Provisional (unread eb89ca6c64ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AudaciousInfiltrator
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
    ))])
    .card();
