// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldsoul Colossus {X}{G}{W}
//! Creature — Elemental, 0/0
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Phase draft 63c9e52fa13a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldsoulColossus
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
