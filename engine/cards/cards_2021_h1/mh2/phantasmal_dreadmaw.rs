// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Dreadmaw {2}{U}{U}
//! Creature — Dinosaur Illusion, 6/6
//!
//! Trample
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread fc73705bdbe6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalDreadmaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
