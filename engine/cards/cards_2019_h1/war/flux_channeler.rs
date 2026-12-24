// Generated from the card store by `just card header`: notes go below the end marker.
//! Flux Channeler {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! Whenever you cast a noncreature spell, proliferate. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 15ffe93eb294, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FluxChanneler
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&Effect::Proliferate),
    ])
    .card();
