// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciplined Duelist {G}{W}{U}
//! Creature — Human Citizen, 2/1
//!
//! Double strike
//! This creature enters with a shield counter on it. (If it would be dealt damage or destroyed,
//! remove a shield counter from it instead.)
// End of the generated card header.
// Phase draft a229579277c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisciplinedDuelist
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::Shield,
        &Amount::Fixed(1),
    ))])
    .card();
