// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Devastator {X}{R}
//! Creature — Dragon Hydra, 0/0
//!
//! Flying, haste
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 06b7ce33550d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanDevastator
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
