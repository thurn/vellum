// Generated from the card store by `just card header`: notes go below the end marker.
//! Gossamer Phantasm {1}{U}
//! Creature — Illusion, 2/1
//!
//! Flying
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread 100d4b21d85a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GossamerPhantasm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
