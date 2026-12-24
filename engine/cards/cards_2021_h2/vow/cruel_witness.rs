// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Witness {2}{U}{U}
//! Creature — Bird Horror, 3/3
//!
//! Flying
//! Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may
//! put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 009d8cb096e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelWitness
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&surveil(you(), 1)),
    ])
    .card();
