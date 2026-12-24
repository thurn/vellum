// Generated from the card store by `just card header`: notes go below the end marker.
//! Anodet Lurker {5}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature dies, you gain 3 life.
// End of the generated card header.
// Provisional (unread 4733453f0bc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnodetLurker
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3))])
    .card();
