// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Project {6}{R}
//! Creature — Elemental, 0/0
//!
//! Trample
//! This creature enters with X +1/+1 counters on it, where X is the total mana value of instant and
//! sorcery cards in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoProject
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::ManaValue(cards_in(Zone::Graveyard, &you(), instant_or_sorcery())),
    ))])
    .card();
