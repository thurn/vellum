// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Smiter {1}{G}{W}
//! Creature — Elephant Soldier, 4/4
//!
//! This spell can't be countered.
//! If a spell or ability an opponent controls causes you to discard this card, put it onto the
//! battlefield instead of putting it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonSmiter
    .abilities(&[
        Ability::rule_change(&vellum_card::CANT_BE_COUNTERED),
        Ability::discarded_onto_battlefield(),
    ])
    .card();
