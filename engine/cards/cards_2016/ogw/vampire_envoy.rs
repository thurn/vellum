// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Envoy {2}{B}
//! Creature — Vampire Cleric Ally, 1/4
//!
//! Flying
//! Whenever this creature becomes tapped, you gain 1 life.
// End of the generated card header.
// Provisional (unread 1c3c21d3817c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireEnvoy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&gain_life(you(), 1))])
    .card();
