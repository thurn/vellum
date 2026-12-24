// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Machine {7}
//! Artifact Creature — Construct, 4/4
//!
//! {3}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 84e08f89fe8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicMachine
    .abilities(&[Ability::activated(Cost::mana(mana("{3}"))).effect(&regenerate(this()))])
    .card();
