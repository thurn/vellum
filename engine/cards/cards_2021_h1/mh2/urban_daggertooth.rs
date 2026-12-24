// Generated from the card store by `just card header`: notes go below the end marker.
//! Urban Daggertooth {2}{G}{G}
//! Creature — Dinosaur, 4/3
//!
//! Vigilance
//! Enrage — Whenever this creature is dealt damage, proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 08116d347638, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrbanDaggertooth
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&Effect::Proliferate)])
    .card();
