// Generated from the card store by `just card header`: notes go below the end marker.
//! Gyre Engineer {1}{G}{U}
//! Creature — Vedalken Wizard, 1/1
//!
//! {T}: Add {G}{U}.
// End of the generated card header.
// Provisional (unread cb82d972ab64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GyreEngineer
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
    )])
    .card();
