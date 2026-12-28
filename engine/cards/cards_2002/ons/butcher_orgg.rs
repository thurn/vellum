// Generated from the card store by `just card header`: notes go below the end marker.
//! Butcher Orgg {4}{R}{R}{R}
//! Creature — Orgg, 6/6
//!
//! You may assign this creature's combat damage divided as you choose among defending player and/or
//! any number of creatures they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ButcherOrgg
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::DividedAmongDefendingAndCreatures,
    ))])
    .card();
