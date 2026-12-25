// Generated from the card store by `just card header`: notes go below the end marker.
//! Tar Pit Warrior {2}{B}
//! Creature — Cyclops Warrior, 3/4
//!
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread d40bf752c3a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarPitWarrior
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();
