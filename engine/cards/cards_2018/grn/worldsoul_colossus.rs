// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldsoul Colossus {X}{G}{W}
//! Creature — Elemental, 0/0
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 63c9e52fa13a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldsoulColossus
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
