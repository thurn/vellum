// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrahydrox {3}{U/R}
//! Creature — Weird, 3/3
//!
//! ({U/R} can be paid with either {U} or {R}.)
//! When this creature becomes the target of a spell or ability, return this creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread df5dd4b8b22d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Petrahydrox
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
