// Generated from the card store by `just card header`: notes go below the end marker.
//! Flux Channeler {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! Whenever you cast a noncreature spell, proliferate. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 15ffe93eb294: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FluxChanneler
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&Effect::Proliferate),
    ])
    .card();
