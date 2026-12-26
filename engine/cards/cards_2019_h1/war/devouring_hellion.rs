// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Hellion {2}{R}
//! Creature — Hellion, 2/2
//!
//! As this creature enters, you may sacrifice any number of creatures and/or planeswalkers. If you
//! do, it enters with twice that many +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEVOUR: Replacement = Replacement::devour(
    2,
    &Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
);

pub static CARD: CardDef = Printed::DevouringHellion
    .abilities(&[Ability::devour_filtered(&DEVOUR)])
    .card();
