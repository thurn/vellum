// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Abomination {1}{U}{U}
//! Creature — Illusion, 5/5
//!
//! Defender
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread 5bed8b26c9e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalAbomination
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
