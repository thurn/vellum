// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Dragon {2}{U}{U}
//! Creature — Dragon Illusion, 5/5
//!
//! Flying
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread 9a5941a5e2f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
