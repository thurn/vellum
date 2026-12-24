// Generated from the card store by `just card header`: notes go below the end marker.
//! Fen Hauler {6}{B}
//! Creature — Insect, 5/5
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! This creature can't be blocked by artifact creatures.
// End of the generated card header.
// Provisional (unread aebe67715f2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FenHauler
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
    ))])
    .card();
