// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Skaabs {3}{U}{U}
//! Creature — Zombie, 4/4
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessSkaabs
    .abilities(&[Ability::undying()])
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .card();
