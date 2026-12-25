// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Repurposer {2}{G}
//! Creature — Eldrazi Drone, 3/3
//!
//! Devoid (This card has no color.)
//! When you cast this spell and when this creature dies, create a 0/1 colorless Eldrazi Spawn
//! creature token with "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const CAST_OR_DIES: Trigger = Trigger::CAST.also(&Trigger::DIES);

pub static CARD: CardDef = Printed::EldraziRepurposer
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&CAST_OR_DIES)
        .in_zones(ZoneSet::STACK.union(ZoneSet::BATTLEFIELD))
        .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 1))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
