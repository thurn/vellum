// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Shieldback {U}
//! Creature — Turtle Illusion, 1/3
//!
//! When this creature becomes the target of a spell or ability, sacrifice it.
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread c88d53c9c1fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalShieldback
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
