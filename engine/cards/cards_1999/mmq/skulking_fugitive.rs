// Generated from the card store by `just card header`: notes go below the end marker.
//! Skulking Fugitive {2}{B}
//! Creature — Horror Mercenary, 3/4
//!
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread 63907820896c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkulkingFugitive
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
