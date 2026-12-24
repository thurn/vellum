// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Daggertooth {2}{G}
//! Creature — Dinosaur, 3/2
//!
//! Enrage — Whenever this creature is dealt damage, you gain 2 life.
// End of the generated card header.
// Provisional (unread 08e651a4a3da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousDaggertooth
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&gain_life(you(), 2))])
    .card();
