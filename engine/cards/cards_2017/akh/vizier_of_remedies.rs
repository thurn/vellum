// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of Remedies {1}{W}
//! Creature — Human Cleric, 2/1
//!
//! If one or more -1/-1 counters would be put on a creature you control, that many -1/-1 counters
//! minus one are put on it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfRemedies
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &creature_you_control(),
        Some(CounterKind::MinusOne),
        false,
        Rewrite::Minus(1),
    ))])
    .card();
