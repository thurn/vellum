// Generated from the card store by `just card header`: notes go below the end marker.
//! Skulking Knight {2}{B}
//! Creature — Zombie Knight, 3/3
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! When this creature becomes the target of a spell or ability, sacrifice it.
// End of the generated card header.
// Provisional (unread 641174378238, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkulkingKnight
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
        Ability::flanking(),
    ])
    .card();
